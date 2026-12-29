# ソースからビルド

ほとんどの方はこのページは不要です:[ダウンロードページ](install.md)に、Windows・Mac・Linux用の完成したゲームがあります。スクリプトとそのオプションの詳細は
[`build/README.md`](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/build/README.md)に書かれています。

`release`ブランチをビルドします。これは、Linux・Windows・macOSで完全な検査に合格した最後のコミットを含んでいます。

## インストーラースクリプトを使う（推奨）

`build/`のスクリプトは、`oxysol`を`~/.cargo/bin`（Windowsでは`%USERPROFILE%\.cargo\bin`）にビルドしてインストールする前に、必要な依存関係をすべて確認します:

- `--check` — すべての依存関係を確認し、不足している各項目とそのインストールコマンドを表示し、不足がある場合は終了コード`1`で終了します
- `--list` — 不足している依存関係と、お使いのシステムでのインストールコマンドを一覧します
- `--install` — パッケージマネージャーで不足している依存関係をインストールする前に確認し、再確認して、2回目の確認が合格した場合にのみビルドします
- `--no-audio` — LinuxでALSA/`pkg-config`の確認をスキップし、`--no-default-features`を付けてビルドします

モードフラグがない場合、対話型のターミナルではモードを尋ねられます。非対話型の実行は`--list`と同じ動作です。

**LinuxとmacOS**（`--check`と`--list`はCIで確認済み。`--install`は未確認）:

```sh
curl -fsSL https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.sh | sh -s -- --list
```

**Windows（PowerShell）**（`--check`と`--list`はWindowsで確認済み。`--install`は未確認）:

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.ps1))) --list
```

不足している依存関係をインストールしてビルドするには、`--list`を`--install`に置き換えてください。

## 手動の手順

**Rustが必要です。**[rustup](https://rustup.rs)でインストールしてください。正確なツールチェーンは`rust-toolchain.toml`に固定されています。rustupが自動的にそれを拾い、最初のビルド時にインストールするので、ほかの設定は不要です。ビルドでは少量のCコード（SQLite）もコンパイルするため、Cツールチェーンも必要です:

- **Windows:** 「Desktop development with C++」ワークロード付きのVisual Studio Build Tools（またはVisual Studio）。rustupがインストールを提案します
- **macOS:** Xcodeのコマンドラインツール: `xcode-select --install`
- **Linux:** Cコンパイラ（`gcc`または`cc`）、`curl`、`tar`。サウンドには`pkg-config`とALSAのヘッダーも必要です。例えばDebian・Ubuntuでは`sudo apt install build-essential pkg-config libasound2-dev`。これらがない場合は、`cargo build --release --no-default-features`でビルドしてください。サウンドが抜けます

最初のビルドには数分かかります。

## Windows（PowerShell）

2026-11-19にWindows 10で確認済み。

```powershell
curl.exe -L -o oxysol-source.zip https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.zip
Expand-Archive oxysol-source.zip -DestinationPath oxysol-source
cd oxysol-source\oXyFlow.Solitaire-release
cargo build --release
.\target\release\oxysol.exe
```

## Linux

未確認: コマンドは書かれていますが、まだ実行していません。

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## macOS

未確認: コマンドは書かれていますが、まだ実行していません。

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## プログラムの置き場所

ビルドは、展開したフォルダ内の`target/release/oxysol`（Windowsでは`target\release\oxysol.exe`）にプログラムを書き出します。そこから実行するか、`PATH`上のフォルダにコピーしてください。

## 別の方法: cargo install

cargoを使えば、1ステップでプログラムを取得・ビルド・インストールできます。上のものと同じ要件が必要です。

```sh
cargo install --git https://github.com/beoArcha/oXyFlow.Solitaire --branch release --locked oxysol
```

これにより、rustupが`PATH`に追加するcargoの`bin`フォルダ（`~/.cargo/bin`、Windowsでは`%USERPROFILE%\.cargo\bin`）に`oxysol`が置かれます。そして`oxysol`を実行します。2026-11-19にWindows 10で確認済み。LinuxとmacOSでは未確認です。

更新するには、手順を繰り返してください。ダウンロードには常に最新の`release`ブランチが入ります。
