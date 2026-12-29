use std::path::Path;

use windows_sys::Win32::Foundation::{HMODULE, MAX_PATH};
use windows_sys::Win32::System::Diagnostics::Debug::{
    AddVectoredExceptionHandler, EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS,
};
use windows_sys::Win32::System::LibraryLoader::{
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
    GetModuleFileNameW, GetModuleHandleExW,
};

use crate::log;

pub(crate) fn install() {
    // SAFETY: `on_vectored_exception` has the exact `PVECTORED_EXCEPTION_HANDLER` ABI.
    unsafe {
        AddVectoredExceptionHandler(1, Some(on_vectored_exception));
    }
}

fn format_addr(addr: usize) -> String {
    let mut module: HMODULE = std::ptr::null_mut();
    // SAFETY: Passing `GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | UNCHANGED_REFCOUNT` with an address
    // safely queries the containing module without altering refcounts.
    let ok = unsafe {
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            addr as *const u16,
            &raw mut module,
        )
    };
    if ok == 0 || module.is_null() {
        return format!("{addr:#010x}");
    }

    let mut buf = [0u16; MAX_PATH as usize];
    // SAFETY: `module` is a valid module handle and `buf` is writable.
    let len = unsafe { GetModuleFileNameW(module, buf.as_mut_ptr(), buf.len() as u32) };
    let name = if len > 0 && (len as usize) < buf.len() {
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        Path::new(&full)
            .file_name()
            .map_or(full.clone(), |f| f.to_string_lossy().into_owned())
    } else {
        String::from("unknown")
    };
    let offset = addr.saturating_sub(module as usize);
    format!("{addr:#010x} ({name}+{offset:#x})")
}

unsafe extern "system" fn on_vectored_exception(info: *mut EXCEPTION_POINTERS) -> i32 {
    if info.is_null() {
        return EXCEPTION_CONTINUE_SEARCH;
    }

    // SAFETY: Windows passes a valid `EXCEPTION_POINTERS` struct to the VEH handler.
    let (record, ctx) = unsafe {
        let ep = &*info;
        if ep.ExceptionRecord.is_null() || ep.ContextRecord.is_null() {
            return EXCEPTION_CONTINUE_SEARCH;
        }
        (&*ep.ExceptionRecord, &*ep.ContextRecord)
    };

    let code = record.ExceptionCode as u32;
    if !matches!(
        code,
        0xC000_0005 | 0xC000_001D | 0xC000_0094 | 0xC000_00FD | 0xC000_0374
    ) {
        return EXCEPTION_CONTINUE_SEARCH;
    }
    let addr = record.ExceptionAddress as usize;
    log::info(&format!(
        "CRASH code={code:#010x} addr={}",
        format_addr(addr)
    ));
    log::info(&format!(
        "REGS eip={:#010x} esp={:#010x} ebp={:#010x} eax={:#010x} ebx={:#010x} ecx={:#010x} edx={:#010x} esi={:#010x} edi={:#010x}",
        ctx.Eip, ctx.Esp, ctx.Ebp, ctx.Eax, ctx.Ebx, ctx.Ecx, ctx.Edx, ctx.Esi, ctx.Edi
    ));

    // Walk up to 16 stack dwords looking for code addresses inside loaded modules.
    let esp = ctx.Esp as usize;
    if esp > 0x10000 {
        for idx in 0..32usize {
            let slot = (esp + idx * 4) as *const usize;
            // SAFETY: Stack slots near `ESP` are mapped in the crashing thread's stack.
            let val = unsafe { *slot };
            if val > 0x0040_0000 {
                let mut m: HMODULE = std::ptr::null_mut();
                // SAFETY: Non-refcounted address lookup.
                let ok = unsafe {
                    GetModuleHandleExW(
                        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS
                            | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                        val as *const u16,
                        &raw mut m,
                    )
                };
                if ok != 0 && !m.is_null() {
                    log::info(&format!("STACK[+{:#04x}] = {}", idx * 4, format_addr(val)));
                }
            }
        }
    }

    EXCEPTION_CONTINUE_SEARCH
}
