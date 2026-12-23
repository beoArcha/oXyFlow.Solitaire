'use strict';

// Fails when a folder with the files of a release lacks a file that the download page links to, so that the
// fault is found before the release is published.
//   node docs/site/check-release.js <folder>

const fs = require('node:fs');
const { linkedFiles } = require('./builder/release.js');

const [folder] = process.argv.slice(2);
if (!folder) {
  console.error('usage: node docs/site/check-release.js <folder>');
  process.exit(2);
}
try {
  const files = linkedFiles({ tagName: folder, assets: fs.readdirSync(folder).map((name) => ({ name })) });
  console.log(`download page: all ${files.length} linked files are in ${folder}`);
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
