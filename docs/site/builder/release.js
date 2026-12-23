'use strict';

const RELEASES_URL = 'https://github.com/beoArcha/oXyFlow.Solitaire/releases';
const CHECKSUMS = 'SHA256SUMS';

/**
 * The files the download page offers, by the end of their names. Those for the common processor come first;
 * `main` counts the installers with a button that stands out.
 */
const SYSTEMS = {
  windows: {
    main: 1,
    install: ['-windows-x64-setup.exe', '-windows-arm64-setup.exe'],
    portable: ['-x86_64-pc-windows-msvc-portable.zip', '-aarch64-pc-windows-msvc-portable.zip'],
  },
  mac: {
    main: 1,
    install: ['-macos-arm64.pkg'],
    portable: ['-aarch64-apple-darwin-portable.tar.gz'],
  },
  linux: {
    main: 2,
    install: ['_amd64.deb', '-1.x86_64.rpm', '_arm64.deb', '-1.aarch64.rpm'],
    portable: ['-x86_64-unknown-linux-musl-portable.tar.gz', '-aarch64-unknown-linux-musl-portable.tar.gz'],
  },
};

/** The one file of a release whose name ends with `ending`; a page never links to a file that is not there. */
function assetOf(release, ending) {
  const found = release.assets.filter(({ name }) => name.endsWith(ending));
  if (found.length !== 1) {
    throw new Error(`the download page needs one file "*${ending}" in ${release.tagName}, found ${found.length}`);
  }
  return found[0];
}

function linkedFiles(release) {
  const endings = Object.values(SYSTEMS).flatMap(({ install, portable }) => [...install, ...portable]);
  return [...endings, CHECKSUMS].map((ending) => assetOf(release, ending));
}

function versionOf(release) {
  return release.tagName.replace(/^v/, '');
}

module.exports = { CHECKSUMS, RELEASES_URL, SYSTEMS, assetOf, linkedFiles, versionOf };
