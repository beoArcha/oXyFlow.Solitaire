# 从源代码构建

大多数人用不到这一页：[下载页面](install.md)提供了适用于 Windows、Mac 和 Linux 的现成游戏。所有脚本及其选项的完整说明见 [`build/README.md`](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/build/README.md)。

要构建的是 `release` 分支，它包含在 Linux、Windows 和 macOS 上通过完整检查的最新提交。

## 使用安装脚本（推荐）

`build/` 中的脚本会先检查所有必需的依赖项，再把 `oxysol` 构建并安装到 `~/.cargo/bin`（Windows 上为 `%USERPROFILE%\.cargo\bin`）：

- `--check` — 检查所有依赖项，输出每个缺少的部分及其安装命令，如果有缺失则以代码 `1` 退出。
- `--list` — 列出所有缺少的依赖项以及适用于当前系统的安装命令。
- `--install` — 通过系统的包管理器安装缺少的依赖项之前会先询问，随后重新检查，只有第二次检查通过才会构建。
- `--no-audio` — 在 Linux 上跳过 ALSA/`pkg-config` 检查，并使用 `--no-default-features` 构建。

不加模式参数时，交互式终端会询问要使用哪种模式；非交互式运行则等同于 `--list`。

**Linux 和 macOS**（`--check` 和 `--list` 已在 CI 中验证；`--install` 尚未验证）：

```sh
curl -fsSL https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.sh | sh -s -- --list
```

**Windows（PowerShell）**（`--check` 和 `--list` 已在 Windows 上验证；`--install` 尚未验证）：

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.ps1))) --list
```

把 `--list` 换成 `--install`，即可安装缺少的依赖项并构建。

## 手动步骤

**需要 Rust**。请用 [rustup](https://rustup.rs) 安装。确切的工具链固定在 `rust-toolchain.toml` 中；rustup 会自动识别，并在第一次构建时安装，因此不需要其他设置。构建过程还会编译少量 C 代码（SQLite），所以还需要 C 工具链：

- **Windows**：安装 Visual Studio Build Tools（或 Visual Studio），并勾选“使用 C++ 的桌面开发”工作负载。rustup 会提示安装它们。
- **macOS**：Xcode 命令行工具：`xcode-select --install`。
- **Linux**：C 编译器（`gcc` 或 `cc`）、`curl` 和 `tar`。如需声音，还需要 `pkg-config` 和 ALSA 头文件，例如在 Debian 和 Ubuntu 上运行 `sudo apt install build-essential pkg-config libasound2-dev`。如果没有这些，请用 `cargo build --release --no-default-features` 构建，这样会禁用声音。

首次构建需要几分钟。

## Windows（PowerShell）

已于 2026-11-19 在 Windows 10 上验证。

```powershell
curl.exe -L -o oxysol-source.zip https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.zip
Expand-Archive oxysol-source.zip -DestinationPath oxysol-source
cd oxysol-source\oXyFlow.Solitaire-release
cargo build --release
.\target\release\oxysol.exe
```

## Linux

尚未验证：这些命令已经写好，但还没有运行过。

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## macOS

尚未验证：这些命令已经写好，但还没有运行过。

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## 程序放在哪里

构建完成后，程序位于解压文件夹中的 `target/release/oxysol`（Windows 上为 `target\release\oxysol.exe`）。可以直接从那里运行，也可以把它复制到 `PATH` 中的某个文件夹。

## 另一种方式：cargo install

如果愿意，也可以用 cargo 一步完成下载、构建和安装。它需要与上面相同的依赖项。

```sh
cargo install --git https://github.com/beoArcha/oXyFlow.Solitaire --branch release --locked oxysol
```

这会把 `oxysol` 放进 cargo 的 `bin` 文件夹（`~/.cargo/bin`，Windows 上为 `%USERPROFILE%\.cargo\bin`），rustup 已将该文件夹加入 `PATH`。然后运行 `oxysol` 即可。已于 2026-11-19 在 Windows 10 上验证；Linux 和 macOS 上尚未验证。

要更新时，重复这些步骤即可：下载内容始终是最新的 `release` 分支。
