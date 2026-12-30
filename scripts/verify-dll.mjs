import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { parseArgs } from "node:util";

const IMAGE_FILE_MACHINE_I386 = 0x014c;
const IMAGE_FILE_DLL = 0x2000;
const PE32_MAGIC = 0x010b;
const PDB_MAGIC = "Microsoft C/C++ MSF 7.00\r\n\x1aDS\0\0\0";

export const REQUIRED_EXPORTS = [
  "ijlErrorStr",
  "ijlFree",
  "ijlGetLibVersion",
  "ijlInit",
  "ijlRead",
  "ijlWrite",
];

// MSVC link.exe may also export `DllMain` alongside the .def exports.
const OPTIONAL_EXPORTS = new Set(["DllMain"]);

const readCString = (buffer, offset) => {
  let end = offset;
  while (end < buffer.length && buffer[end] !== 0) {
    end += 1;
  }
  return buffer.toString("ascii", offset, end);
};

const rvaToOffset = (rva, sections) => {
  for (const section of sections) {
    const span = Math.max(section.virtualSize, section.rawSize);
    if (rva >= section.virtualAddress && rva < section.virtualAddress + span) {
      const offset = section.rawPointer + (rva - section.virtualAddress);
      if (offset < section.rawPointer + section.rawSize) {
        return offset;
      }
    }
  }
  throw new Error(`RVA 0x${rva.toString(16)} is outside all PE sections`);
};

export const inspectPe32Dll = (buffer) => {
  if (buffer.length < 0x40 || buffer.toString("ascii", 0, 2) !== "MZ") {
    throw new Error("missing MZ DOS header");
  }
  const peOffset = buffer.readUInt32LE(0x3c);
  if (
    peOffset + 24 > buffer.length ||
    buffer.toString("ascii", peOffset, peOffset + 4) !== "PE\0\0"
  ) {
    throw new Error("missing PE signature");
  }

  const coffOffset = peOffset + 4;
  const machine = buffer.readUInt16LE(coffOffset);
  const numberOfSections = buffer.readUInt16LE(coffOffset + 2);
  const sizeOfOptionalHeader = buffer.readUInt16LE(coffOffset + 16);
  const characteristics = buffer.readUInt16LE(coffOffset + 18);

  if (machine !== IMAGE_FILE_MACHINE_I386) {
    throw new Error(
      `expected 32-bit x86 PE (machine 0x014c), got 0x${machine.toString(16)}`
    );
  }
  if ((characteristics & IMAGE_FILE_DLL) === 0) {
    throw new Error("PE file does not have IMAGE_FILE_DLL characteristic");
  }

  const optionalOffset = coffOffset + 20;
  const magic = buffer.readUInt16LE(optionalOffset);
  if (magic !== PE32_MAGIC) {
    throw new Error(
      `expected PE32 optional header (0x010b), got 0x${magic.toString(16)}`
    );
  }

  const exportDirRva = buffer.readUInt32LE(optionalOffset + 96);
  const exportDirSize = buffer.readUInt32LE(optionalOffset + 100);
  if (exportDirRva === 0 || exportDirSize === 0) {
    throw new Error("PE image has no export directory");
  }

  const sectionTableOffset = optionalOffset + sizeOfOptionalHeader;
  const sections = [];
  for (let index = 0; index < numberOfSections; index += 1) {
    const entryOffset = sectionTableOffset + index * 40;
    sections.push({
      virtualSize: buffer.readUInt32LE(entryOffset + 8),
      virtualAddress: buffer.readUInt32LE(entryOffset + 12),
      rawSize: buffer.readUInt32LE(entryOffset + 16),
      rawPointer: buffer.readUInt32LE(entryOffset + 20),
    });
  }

  const exportDirOffset = rvaToOffset(exportDirRva, sections);
  const numberOfNames = buffer.readUInt32LE(exportDirOffset + 24);
  const addressOfNamesRva = buffer.readUInt32LE(exportDirOffset + 32);
  const addressOfNamesOffset = rvaToOffset(addressOfNamesRva, sections);

  const exports = [];
  for (let index = 0; index < numberOfNames; index += 1) {
    const nameRva = buffer.readUInt32LE(addressOfNamesOffset + index * 4);
    exports.push(readCString(buffer, rvaToOffset(nameRva, sections)));
  }

  return { machine, characteristics, exports: exports.sort() };
};

export const verifyPdb = (buffer) => {
  if (
    buffer.length < PDB_MAGIC.length ||
    buffer.subarray(0, PDB_MAGIC.length).toString("binary") !== PDB_MAGIC
  ) {
    throw new Error("invalid PDB file header (expected MSF 7.00)");
  }
};

const main = () => {
  const { values, positionals } = parseArgs({
    allowPositionals: true,
    options: {
      pdb: { type: "string" },
    },
  });
  const dllPath =
    positionals[0] ?? "target/i686-pc-windows-msvc/release/ijl15.dll";
  const dllBuffer = readFileSync(dllPath);
  const info = inspectPe32Dll(dllBuffer);

  const missing = REQUIRED_EXPORTS.filter(
    (name) => !info.exports.includes(name)
  );
  if (missing.length > 0) {
    throw new Error(
      `missing required exports in ${dllPath}: ${missing.join(", ")} (found: ${info.exports.join(", ")})`
    );
  }
  const unexpected = info.exports.filter(
    (name) => !REQUIRED_EXPORTS.includes(name) && !OPTIONAL_EXPORTS.has(name)
  );
  if (unexpected.length > 0) {
    throw new Error(
      `unexpected exports in ${dllPath}: ${unexpected.join(", ")}`
    );
  }

  if (values.pdb) {
    verifyPdb(readFileSync(values.pdb));
  }

  console.log(
    `Verified ${dllPath} (PE32 i386 DLL, exports=[${info.exports.join(", ")}]${values.pdb ? `, pdb=${values.pdb}` : ""})`
  );
};

if (
  process.argv[1] &&
  import.meta.url === pathToFileURL(process.argv[1]).href
) {
  try {
    main();
  } catch (error) {
    console.error(error instanceof Error ? error.message : String(error));
    process.exit(1);
  }
}
