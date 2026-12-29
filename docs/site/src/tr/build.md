# Kaynaktan derleme

Çoğu kişinin bu sayfaya ihtiyacı yoktur: [indirme sayfasında](install.md) Windows, Mac ve Linux için hazır oyun vardır.
Betikler ve seçenekleri tam olarak
[`build/README.md`](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/build/README.md) dosyasında anlatılır.

`release` dalını derlersiniz; bu dal Linux, Windows ve macOS'ta tam denetimden geçen son commit'i içerir.

## Kurulum betiklerini kullanma (önerilir)

`build/` içindeki betikler, `oxysol` programını `~/.cargo/bin` (Windows'ta `%USERPROFILE%\.cargo\bin`) içine
derleyip kurmadan önce gerekli her bileşeni denetler:

- `--check` — tüm bileşenleri denetler, eksik her parçayı kurulum komutuyla yazdırır ve bir şey eksikse `1` çıkış koduyla sonlanır.
- `--list` — eksik her bileşeni ve sisteminiz için kurulum komutunu listeler.
- `--install` — eksik bileşenleri paket yöneticinizle kurmadan önce sorar, yeniden denetler ve yalnızca ikinci denetim
  geçerse derler.
- `--no-audio` — Linux'ta ALSA/`pkg-config` denetimini atlar ve `--no-default-features` ile derler.

Bir mod bayrağı olmadan etkileşimli bir terminal hangi modun kullanılacağını sorar; etkileşimsiz çalıştırma `--list`
gibi davranır.

**Linux ve macOS** (`--check` ve `--list` CI'da doğrulandı; `--install` henüz doğrulanmadı):

```sh
curl -fsSL https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.sh | sh -s -- --list
```

**Windows (PowerShell)** (`--check` ve `--list` Windows'ta doğrulandı; `--install` henüz doğrulanmadı):

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.ps1))) --list
```

Eksik bileşenleri kurmak ve derlemek için `--list` yerine `--install` yazın.

## Elle adımlar

**Rust gerekir.** [rustup](https://rustup.rs) ile kurun. Tam araç zinciri `rust-toolchain.toml` dosyasında
sabitlenmiştir; rustup bunu kendisi algılar ve ilk derlemede kurar, bu yüzden başka bir ayar gerekmez.
Derleme ayrıca biraz C kodu (SQLite) derler, bu yüzden bir C araç zinciri gerekir:

- **Windows:** “C++ ile masaüstü geliştirme” iş yüküyle Visual Studio Build Tools (veya Visual Studio).
  rustup bunları kurmayı önerir.
- **macOS:** Xcode komut satırı araçları: `xcode-select --install`.
- **Linux:** bir C derleyicisi (`gcc` veya `cc`), `curl` ve `tar`. Ses için ayrıca `pkg-config` ve ALSA başlıkları
  gerekir, örneğin Debian ve Ubuntu'da `sudo apt install build-essential pkg-config libasound2-dev`. Bunlar
  olmadan `cargo build --release --no-default-features` ile derleyin; bu durumda ses olmaz.

İlk derleme birkaç dakika sürer.

## Windows (PowerShell)

Windows 10'da 19.11.2026 tarihinde doğrulandı.

```powershell
curl.exe -L -o oxysol-source.zip https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.zip
Expand-Archive oxysol-source.zip -DestinationPath oxysol-source
cd oxysol-source\oXyFlow.Solitaire-release
cargo build --release
.\target\release\oxysol.exe
```

## Linux

Henüz doğrulanmadı: komutlar yazıldı, çalıştırılmadı.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## macOS

Henüz doğrulanmadı: komutlar yazıldı, çalıştırılmadı.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## Program nerede oluşur

Derleme, programı açtığınız klasörün içindeki `target/release/oxysol` (Windows'ta `target\release\oxysol.exe`)
konumuna yazar. Oradan çalıştırın ya da `PATH` değerinizdeki bir klasöre kopyalayın.

## Alternatif: cargo install

İsterseniz cargo programı tek adımda indirebilir, derleyebilir ve kurabilir. Yukarıdaki gereksinimlerin aynısına ihtiyaç
duyar.

```sh
cargo install --git https://github.com/beoArcha/oXyFlow.Solitaire --branch release --locked oxysol
```

Bu, `oxysol` programını cargo'nun `bin` klasörüne (`~/.cargo/bin`, Windows'ta `%USERPROFILE%\.cargo\bin`)
koyar; rustup bu klasörü `PATH` değerinize ekler. Sonra `oxysol` yazın. Windows 10'da 19.11.2026 tarihinde doğrulandı;
Linux ve macOS'ta henüz doğrulanmadı.

Güncellemek için adımları yineleyin: indirme her zaman en yeni `release` dalını içerir.
