'use strict';

// Builds the player site: one mdBook for each language, so that the side menu, the search, the arrows and
// the `lang` of a page belong to one language, also without JavaScript.
// The release is the output of `gh release view <tag> --json tagName,assets`; without one the buttons of the
// download page lead to the files of the release in `sample-release.json`.
//   node docs/site/build.js [--out <folder>] [--release <file>] [--mdbook <program>]

const { spawn } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { parseArgs } = require('node:util');
const { downloadPage } = require('./builder/download.js');
const { homePage } = require('./builder/home.js');
const { LANGUAGES, SITE, SOURCE_CODE, folderOf, textOf } = require('./builder/languages.js');
const { SITE_URL, finishBook, pagesIn, writeOldAddress } = require('./builder/pages.js');
const { versionOf } = require('./builder/release.js');
const { NOT_FOUND_PAGE, writeSitemap } = require('./builder/search.js');
const { summaryOf } = require('./builder/summary.js');

const PARALLEL_BUILDS = 4;
const SAMPLE_RELEASE = path.join(SITE, 'sample-release.json');
const BOOK_FILES = ['book.toml', 'site.css', 'site.js', 'src'];
const ICONS = path.join(SITE, '..', '..', 'assets', 'icon');
/** mdBook takes these two from the folder `theme` instead of its own icon. The simpler drawing stays clear in a browser tab. */
const FAVICONS = { 'favicon.svg': 'oxysol-32.svg', 'favicon.png': path.join('generated', 'oxysol-256.png') };

function options() {
  const { values } = parseArgs({
    options: {
      out: { type: 'string', default: path.join(SITE, 'book') },
      release: { type: 'string', default: SAMPLE_RELEASE },
      mdbook: { type: 'string', default: 'mdbook' },
    },
  });
  return { ...values, out: path.resolve(values.out) };
}

function prepare(work, release) {
  for (const file of BOOK_FILES) {
    fs.cpSync(path.join(SITE, file), path.join(work, file), { recursive: true });
  }
  for (const [name, source] of Object.entries(FAVICONS)) {
    fs.cpSync(path.join(ICONS, source), path.join(work, 'theme', name));
  }
  const src = path.join(work, 'src');
  const summary = fs.readFileSync(path.join(src, 'SUMMARY.md'), 'utf8');
  for (const language of LANGUAGES) {
    const folder = path.join(src, folderOf(language.code));
    fs.writeFileSync(path.join(folder, 'SUMMARY.md'), summaryOf(summary, language.code, textOf(language.code).menu));
    fs.writeFileSync(path.join(folder, 'index.md'), homePage(language, versionOf(release)));
    fs.writeFileSync(path.join(folder, 'install.md'), downloadPage(language, release));
  }
}

function bookEnvironment({ code, tag }) {
  const own = { MDBOOK_BOOK__LANGUAGE: tag };
  if (code !== SOURCE_CODE) {
    own.MDBOOK_BOOK__SRC = `src/${code}`;
    own.MDBOOK_OUTPUT__HTML__SITE_URL = `/oXyFlow.Solitaire/${folderOf(code)}`;
  }
  return { ...process.env, ...own };
}

function buildBook(work, { out, mdbook }, language) {
  return new Promise((resolve, reject) => {
    const target = path.join(out, folderOf(language.code));
    const child = spawn(mdbook, ['build', work, '--dest-dir', target], { env: bookEnvironment(language), stdio: ['ignore', 'ignore', 'pipe'] });
    let messages = '';
    child.stderr.on('data', (data) => { messages += data; });
    child.on('error', reject);
    child.on('close', (status) => (status === 0 ? resolve() : reject(new Error(`mdbook failed for ${language.code}:\n${messages}`))));
  });
}

/** mdBook empties its target folder, so the book in the root comes before those in the folders below it. */
async function buildBooks(work, given) {
  const [root, ...others] = LANGUAGES;
  await buildBook(work, given, root);
  const worker = async () => {
    for (let language = others.shift(); language; language = others.shift()) {
      await buildBook(work, given, language);
    }
  };
  await Promise.all(Array.from({ length: PARALLEL_BUILDS }, worker));
}

async function main() {
  const given = options();
  const release = JSON.parse(fs.readFileSync(given.release, 'utf8'));
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'oxysol-site-'));
  try {
    prepare(work, release);
    await buildBooks(work, given);
    LANGUAGES.forEach((language) => finishBook(given.out, language, release));
    writeOldAddress(given.out);
    writeSitemap(
      given.out,
      SITE_URL,
      LANGUAGES.map((language) => ({
        language,
        pages: pagesIn(path.join(given.out, folderOf(language.code))).filter((page) => page !== NOT_FOUND_PAGE),
      })),
    );
  } finally {
    fs.rmSync(work, { recursive: true, force: true });
  }
  console.log(`site: ${LANGUAGES.length} languages with ${release.tagName} in ${given.out}`);
}

main().catch((error) => {
  console.error(error.message);
  process.exitCode = 1;
});
