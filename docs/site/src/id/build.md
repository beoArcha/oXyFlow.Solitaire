# Bangun dari kode sumber

Kebanyakan orang tidak perlu halaman ini: di [halaman unduhan](install.md) ada permainan siap pakai untuk Windows, Mac
dan Linux. Skrip dan opsinya dijelaskan lengkap di
[`build/README.md`](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/build/README.md).

Anda membangun cabang `release`, yang berisi commit terakhir yang lolos pemeriksaan penuh di Linux, Windows dan macOS.

## Menggunakan skrip instalasi (disarankan)

Skrip di `build/` memeriksa setiap dependensi yang diperlukan sebelum membangun dan memasang `oxysol` ke `~/.cargo/bin`
(`%USERPROFILE%\.cargo\bin` di Windows):

- `--check` — memeriksa semua dependensi, mencetak setiap bagian yang hilang beserta perintah instalasinya, dan keluar dengan kode `1` jika ada yang hilang.
- `--list` — mendaftar setiap dependensi yang hilang dan perintah instalasi untuk sistem Anda.
- `--install` — bertanya sebelum memasang dependensi yang hilang melalui pengelola paket Anda, memeriksa ulang, dan
  membangun hanya jika pemeriksaan kedua lolos.
- `--no-audio` — melewati pemeriksaan ALSA/`pkg-config` di Linux dan membangun dengan `--no-default-features`.

Tanpa opsi mode, terminal interaktif bertanya mode mana yang dipakai; eksekusi non-interaktif berperilaku seperti `--list`.

**Linux dan macOS** (`--check` dan `--list` diverifikasi di CI; `--install` belum diverifikasi):

```sh
curl -fsSL https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.sh | sh -s -- --list
```

**Windows (PowerShell)** (`--check` dan `--list` diverifikasi di Windows; `--install` belum diverifikasi):

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.ps1))) --list
```

Ganti `--list` dengan `--install` untuk memasang dependensi yang hilang dan membangun.

## Langkah manual

**Rust diperlukan.** Pasang dengan [rustup](https://rustup.rs). Versi toolchain yang tepat ditetapkan di
`rust-toolchain.toml`; rustup mengambilnya sendiri dan memasangnya pada build pertama, jadi Anda tidak perlu pengaturan lain.
Build juga mengompilasi sedikit kode C (SQLite), jadi toolchain C diperlukan:

- **Windows:** Visual Studio Build Tools (atau Visual Studio) dengan beban kerja "Desktop development with C++".
  rustup menawarkan untuk memasangnya.
- **macOS:** alat baris perintah Xcode: `xcode-select --install`.
- **Linux:** kompilator C (`gcc` atau `cc`), `curl` dan `tar`. Untuk suara, `pkg-config` dan header ALSA juga, misalnya
  `sudo apt install build-essential pkg-config libasound2-dev` di Debian dan Ubuntu. Tanpa itu, bangun dengan
  `cargo build --release --no-default-features`, yang menghilangkan suara.

Build pertama memakan waktu beberapa menit.

## Windows (PowerShell)

Diverifikasi di Windows 10 pada 19-11-2026.

```powershell
curl.exe -L -o oxysol-source.zip https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.zip
Expand-Archive oxysol-source.zip -DestinationPath oxysol-source
cd oxysol-source\oXyFlow.Solitaire-release
cargo build --release
.\target\release\oxysol.exe
```

## Linux

Belum diverifikasi: perintah ditulis, belum dijalankan.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## macOS

Belum diverifikasi: perintah ditulis, belum dijalankan.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## Lokasi program

Build menulis program ke `target/release/oxysol` (`target\release\oxysol.exe` di Windows) di dalam folder yang diekstrak.
Jalankan dari sana, atau salin ke folder di `PATH` Anda.

## Alternatif: cargo install

Jika Anda lebih suka, cargo bisa mengambil, membangun dan memasang program dalam satu langkah. Persyaratannya sama
seperti di atas.

```sh
cargo install --git https://github.com/beoArcha/oXyFlow.Solitaire --branch release --locked oxysol
```

Ini menaruh `oxysol` di folder `bin` cargo (`~/.cargo/bin`, atau `%USERPROFILE%\.cargo\bin` di Windows), yang rustup
tambahkan ke `PATH` Anda. Lalu jalankan `oxysol`. Diverifikasi di Windows 10 pada 19-11-2026; di Linux dan macOS belum
diverifikasi.

Untuk memperbarui, ulangi langkah-langkah: unduhan selalu berisi cabang `release` terbaru.
