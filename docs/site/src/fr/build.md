# Compiler depuis les sources

La plupart des gens n’ont pas besoin de cette page : la [page de téléchargement](install.md) a un jeu prêt pour Windows, Mac et Linux. Les scripts et leurs options sont décrits en entier dans
[`build/README.md`](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/build/README.md).

Vous compilez la branche `release`, qui contient le dernier commit ayant passé la vérification complète sous Linux, Windows et macOS.

## Avec les scripts d’installation (recommandé)

Les scripts du dossier `build/` vérifient chaque dépendance requise avant de compiler et d’installer `oxysol` dans `~/.cargo/bin`
(`%USERPROFILE%\.cargo\bin` sous Windows) :

- `--check` — vérifie toutes les dépendances, affiche chaque élément manquant avec sa commande d’installation et se termine avec le code `1` si quelque chose manque.
- `--list` — liste chaque dépendance manquante et la commande d’installation pour votre système.
- `--install` — demande avant d’installer les dépendances manquantes via votre gestionnaire de paquets, revérifie, et ne compile que si la seconde vérification réussit.
- `--no-audio` — ignore la vérification ALSA/`pkg-config` sous Linux et compile avec `--no-default-features`.

Sans option de mode, un terminal interactif demande quel mode utiliser ; une exécution non interactive se comporte comme `--list`.

**Linux et macOS** (`--check` et `--list` vérifiés en CI ; `--install` pas encore vérifié) :

```sh
curl -fsSL https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/main/build/install.sh | sh -s -- --list
```

**Windows (PowerShell)** (`--check` et `--list` vérifiés sous Windows ; `--install` pas encore vérifié) :

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/main/build/install.ps1))) --list
```

Remplacez `--list` par `--install` pour installer les dépendances manquantes et compiler.

## Étapes manuelles

**Rust est requis.** Installez-le avec [rustup](https://rustup.rs). La chaîne d’outils exacte est fixée dans
`rust-toolchain.toml` ; rustup la détecte tout seul et l’installe à la première compilation, vous n’avez donc aucune autre
configuration à faire. La compilation utilise aussi un peu de code C (SQLite) ; il faut donc une chaîne d’outils C :

- **Windows :** les Visual Studio Build Tools (ou Visual Studio) avec la charge de travail « Desktop development with C++ »
  (« Développement desktop en C++ »). rustup propose de les installer.
- **macOS :** les outils en ligne de commande Xcode : `xcode-select --install`.
- **Linux :** un compilateur C (`gcc` ou `cc`), `curl` et `tar`. Pour le son, `pkg-config` et les en-têtes ALSA aussi, par exemple
  `sudo apt install build-essential pkg-config libasound2-dev` sous Debian et Ubuntu. Sans eux, compilez avec
  `cargo build --release --no-default-features`, qui laisse le son de côté.

La première compilation prend quelques minutes.

## Windows (PowerShell)

Vérifié sous Windows 10 le 2026-11-19.

```powershell
curl.exe -L -o oxysol-source.zip https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.zip
Expand-Archive oxysol-source.zip -DestinationPath oxysol-source
cd oxysol-source\oXyFlow.Solitaire-release
cargo build --release
.\target\release\oxysol.exe
```

## Linux

Pas encore vérifié : les commandes sont écrites, pas exécutées.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## macOS

Pas encore vérifié : les commandes sont écrites, pas exécutées.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## Où se trouve le programme

La compilation écrit le programme dans `target/release/oxysol` (`target\release\oxysol.exe` sous Windows), dans le dossier
décompressé. Lancez-le depuis là, ou copiez-le dans un dossier de votre `PATH`.

## Autre possibilité : cargo install

Si vous préférez, cargo peut récupérer, compiler et installer le programme en une étape. Il demande les mêmes prérequis que ci-dessus.

```sh
cargo install --git https://github.com/beoArcha/oXyFlow.Solitaire --branch release --locked oxysol
```

Cela met `oxysol` dans le dossier `bin` de cargo (`~/.cargo/bin`, ou `%USERPROFILE%\.cargo\bin` sous Windows), que rustup
ajoute à votre `PATH`. Puis lancez `oxysol`. Vérifié sous Windows 10 le 2026-11-19 ; pas encore vérifié sous Linux et macOS.

Pour mettre à jour, refaites les étapes : le téléchargement contient toujours la branche `release` la plus récente.
