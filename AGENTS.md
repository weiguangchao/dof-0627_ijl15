# tDNF_0627_ijl15

- [客户端版本对照](docs/client.md)
- [ijl15.dll 已实现功能与来源](docs/implemention.md)：记录当前 `ijl15.dll` 已落地的全部补丁、Hook 点位、源码文件与技术来源，新增或调整功能后同步更新。

## 开发与检查

```bash
cargo fmt --check
cargo clippy --all-targets --target i686-pc-windows-msvc -- -D warnings
cargo test --target i686-pc-windows-msvc
node --test tests/release-notes.test.mjs
```

32 位 Release 产物构建与 PE/导出表/PDB 校验：

```bash
cargo build --release --target i686-pc-windows-msvc
node scripts/verify-dll.mjs \
  target/i686-pc-windows-msvc/release/ijl15.dll \
  --pdb target/i686-pc-windows-msvc/release/ijl15.pdb
```

## 发版流程

1. 在基于 `main` 的分支更新 `Cargo.toml`（及 `Cargo.lock`）版本号为 `X.Y.Z`，确认检查通过并合并 PR 到 `main`。
2. 在 `main` 目标提交上推送 `vX.Y.Z` tag。`Release` 工作流在 `windows-2025` 上校验 tag 位于 `origin/main` 且与 `Cargo.toml` 版本一致、运行全部检查、构建并校验 32 位 `ijl15.dll` 与 `ijl15.pdb`、生成 `SHA256SUMS` 与发布说明并发布到 GitHub Releases（若仓库配置了 `OPENAI_BASE_URL` / `OPENAI_API_KEY` / `OPENAI_MODEL` Secrets 则自动生成亮点摘要，否则自动回退为 GitHub 生成的 changelog）。
