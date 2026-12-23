'use strict';

// Builds the player site: one mdBook for each language, so that the side menu, the search, the arrows and
// the `lang` of a page belong to one language, also without JavaScript.
//   node docs/site/build.js [--out <folder>] [--tag <release tag> --repo <owner/repo>] [--mdbook <program>]

const { spawn } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { parseArgs } = require('node:util');
const { homePage } = require('./builder/home.js');
const { LANGUAGES, SITE, SOURCE_CODE, folderOf, textOf } = require('./builder/languages.js');
const { finishBook, writeOldAddress } = require('./builder/pages.js');
const { summaryOf } = require('./builder/summary.js');

const PARALLEL_BUILDS = 4;
const VERSION_MARK = '{{VERSION}}';
const RELEASE_MARK = '{{RELEASE_URL}}';
const BOOK_FILES = ['book.toml', 'site.css', 'site.js', 'src'];

function options() {
  const { values } = parseArgs({
    options: {
      out: { type: 'string', default: path.join(SITE, 'book') },
      tag: { type: 'string' },
      repo: { type: 'string' },
      mdbook: { type: 'string', default: 'mdbook' },
    },
  });
  if (Boolean(values.tag) !== Boolean(values.repo)) {
    throw new Error('--tag and --repo belong together');
  }
  return { ...values, out: path.resolve(values.out) };
}

function markdownFiles(folder) {
  return fs.readdirSync(folder, { recursive: true }).filter((file) => file.endsWith('.md')).map((file) => path.join(folder, file));
}

/** Puts the release into every page. Without a release the marks stay, for a look at the site on a computer. */
function insertRelease(src, { tag, repo }) {
  if (!tag) {
    return;
  }
  for (const file of markdownFiles(src)) {
    const text = fs.readFileSync(file, 'utf8');
    const filled = text.replaceAll(VERSION_MARK, tag).replaceAll(RELEASE_MARK, `https://github.com/${repo}/releases/tag/${tag}`);
    if (filled.includes('{{')) {
      throw new Error(`${path.relative(src, file)}: a mark was left in the page`);
    }
    fs.writeFileSync(file, filled);
  }
}

function prepare(work, given) {
  for (const file of BOOK_FILES) {
    fs.cpSync(path.join(SITE, file), path.join(work, file), { recursive: true });
  }
  const src = path.join(work, 'src');
  const summary = fs.readFileSync(path.join(src, 'SUMMARY.md'), 'utf8');
  const version = given.tag ? given.tag.replace(/^v/, '') : VERSION_MARK;
  for (const language of LANGUAGES) {
    const folder = path.join(src, folderOf(language.code));
    fs.writeFileSync(path.join(folder, 'SUMMARY.md'), summaryOf(summary, language.code, textOf(language.code).menu.home));
    fs.writeFileSync(path.join(folder, 'index.md'), homePage(language, version));
  }
  insertRelease(src, given);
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
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'oxysol-site-'));
  try {
    prepare(work, given);
    await buildBooks(work, given);
    LANGUAGES.forEach((language) => finishBook(given.out, language));
    writeOldAddress(given.out);
  } finally {
    fs.rmSync(work, { recursive: true, force: true });
  }
  console.log(`site: ${LANGUAGES.length} languages in ${given.out}`);
}

main().catch((error) => {
  console.error(error.message);
  process.exitCode = 1;
});
