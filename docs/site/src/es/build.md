# Compilar desde el código fuente

La mayoría de la gente no necesita esta página: la [página de descarga](install.md) tiene un juego listo para Windows, Mac y Linux. Los
scripts y sus opciones están descritos por completo en
[`build/README.md`](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/build/README.md).

Compilas la rama `release`, que contiene el último commit que pasó la comprobación completa en Linux, Windows y macOS.

## Con los scripts de instalación (recomendado)

Los scripts en `build/` comprueban cada dependencia necesaria antes de compilar e instalar `oxysol` en `~/.cargo/bin`
(`%USERPROFILE%\.cargo\bin` en Windows):

- `--check` — comprueba todas las dependencias, muestra cada parte que falte con su comando de instalación y termina con el código `1` si falta algo.
- `--list` — enumera cada dependencia que falte y el comando de instalación para tu sistema.
- `--install` — pide confirmación antes de instalar las dependencias que falten con tu gestor de paquetes, vuelve a
  comprobar y compila solo si la segunda comprobación pasa.
- `--no-audio` — omite la comprobación de ALSA/`pkg-config` en Linux y compila con `--no-default-features`.

Sin ningún indicador de modo, un terminal interactivo pregunta qué modo usar; una ejecución no interactiva se comporta como
`--list`.

**Linux y macOS** (`--check` y `--list` verificados en CI; `--install` aún no verificado):

```sh
curl -fsSL https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.sh | sh -s -- --list
```

**Windows (PowerShell)** (`--check` y `--list` verificados en Windows; `--install` aún no verificado):

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.ps1))) --list
```

Sustituye `--list` por `--install` para instalar las dependencias que falten y compilar.

## Pasos manuales

**Rust es necesario.** Instálalo con [rustup](https://rustup.rs). La cadena de herramientas exacta está fijada en
`rust-toolchain.toml`; rustup la detecta por sí sola y la instala en la primera compilación, así que no necesitas
ninguna otra configuración. La compilación también compila un poco de código C (SQLite), así que se necesita una
cadena de herramientas de C:

- **Windows:** las Build Tools de Visual Studio (o Visual Studio) con la carga de trabajo «Desarrollo para el escritorio
  con C++». rustup ofrece instalarlas.
- **macOS:** las herramientas de línea de comandos de Xcode: `xcode-select --install`.
- **Linux:** un compilador de C (`gcc` o `cc`), `curl` y `tar`. Para el sonido, también `pkg-config` y las cabeceras de
  ALSA, por ejemplo `sudo apt install build-essential pkg-config libasound2-dev` en Debian y Ubuntu. Sin ellas, compila con
  `cargo build --release --no-default-features`, que deja el sonido fuera.

La primera compilación tarda unos minutos.

## Windows (PowerShell)

Verificado en Windows 10 el 19/11/2026.

```powershell
curl.exe -L -o oxysol-source.zip https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.zip
Expand-Archive oxysol-source.zip -DestinationPath oxysol-source
cd oxysol-source\oXyFlow.Solitaire-release
cargo build --release
.\target\release\oxysol.exe
```

## Linux

Aún no verificado: los comandos están escritos, no ejecutados.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## macOS

Aún no verificado: los comandos están escritos, no ejecutados.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## Dónde acaba el programa

La compilación escribe el programa en `target/release/oxysol` (`target\release\oxysol.exe` en Windows) dentro de la
carpeta descomprimida. Ejecútalo desde ahí, o cópialo a una carpeta de tu `PATH`.

## Alternativa: cargo install

Si lo prefieres, cargo puede descargar, compilar e instalar el programa en un solo paso. Necesita los mismos
requisitos que arriba.

```sh
cargo install --git https://github.com/beoArcha/oXyFlow.Solitaire --branch release --locked oxysol
```

Esto pone `oxysol` en la carpeta `bin` de cargo (`~/.cargo/bin`, o `%USERPROFILE%\.cargo\bin` en Windows), que rustup
añade a tu `PATH`. Luego ejecuta `oxysol`. Verificado en Windows 10 el 19/11/2026; en Linux y macOS aún no está
verificado.

Para actualizar, repite los pasos: la descarga siempre contiene la rama `release` más nueva.
