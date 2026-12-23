'use strict';

const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { test } = require('node:test');
const { downloadPage } = require('./builder/download.js');
const { homePage } = require('./builder/home.js');
const { LANGUAGES, SITE, folderOf, hasText, textOf } = require('./builder/languages.js');
const { SYSTEMS, assetOf, linkedFiles } = require('./builder/release.js');
const { entriesOf, summaryOf } = require('./builder/summary.js');
const { pickLanguage, systemOf } = require('./site.js');

const OFFERED = LANGUAGES.map(({ code }) => code).filter((code) => code !== 'en');
const RELEASE = JSON.parse(fs.readFileSync(path.join(SITE, 'sample-release.json'), 'utf8'));
const SUMMARY = fs.readFileSync(path.join(SITE, 'src', 'SUMMARY.md'), 'utf8');

/** The names of all values, so that two files of texts can be compared without their words. */
function shapeOf(value, name = '') {
  return value !== null && typeof value === 'object'
    ? Object.keys(value).flatMap((key) => shapeOf(value[key], `${name}/${key}`))
    : [name];
}

test('the first language of the browser that the site has is suggested', () => {
  const cases = [
    [['pl-PL', 'en-US'], 'pl'],
    [['en-GB', 'pl'], 'en'],
    [['ko', 'de-AT', 'pl'], 'de'],
    [['pt-PT'], 'pt-br'],
    [['uk_UA'], 'uk'],
    [['zh-Hans-CN'], 'zh'],
    [['ko'], 'en'],
    [['constructor', '__proto__', undefined], 'en'],
    [[], 'en'],
  ];
  for (const [wanted, code] of cases) {
    assert.equal(pickLanguage(wanted, OFFERED), code, String(wanted));
  }
});

test('the system of the visitor is told from the browser', () => {
  const mac = 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)';
  const cases = [
    [{ userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)' }, 'windows'],
    [{ userAgent: mac, maxTouchPoints: 0 }, 'mac'],
    [{ userAgent: mac, maxTouchPoints: 5 }, 'phone'],
    [{ userAgent: 'Mozilla/5.0 (Linux; Android 16)' }, 'phone'],
    [{ userAgent: 'Mozilla/5.0 (X11; Linux x86_64)' }, 'linux'],
    [{}, ''],
  ];
  for (const [browser, system] of cases) {
    assert.equal(systemOf(browser), system, browser.userAgent);
  }
});

test('every file of texts has the texts of the English one', () => {
  const english = shapeOf(textOf('en'));
  for (const { code } of LANGUAGES.filter((language) => hasText(language.code))) {
    assert.deepEqual(shapeOf(textOf(code)), english, code);
    assert.ok(textOf(code).home.under.includes('{version}'), code);
    assert.ok(textOf(code).home.button_for.includes('{system}'), code);
  }
});

test('the book of a language has the pages of that language only', () => {
  for (const { code } of LANGUAGES) {
    const entries = entriesOf(SUMMARY, code);
    assert.ok(entries.some((entry) => entry.includes('](rules.md)')), code);
    for (const entry of entries) {
      const target = entry.match(/\]\(([^)]+)\)/)[1];
      assert.ok(fs.existsSync(path.join(SITE, 'src', folderOf(code), target)), `${code}: ${target}`);
    }
    assert.ok(summaryOf(SUMMARY, code, { home: 'Home', download: 'Get' }).includes('[Home](index.md)\n\n- [Get](install.md)\n- ['), code);
  }
});

test('a start page shows its version, its picture and every language', () => {
  for (const language of LANGUAGES) {
    const page = homePage(language, '1.2.3');
    assert.ok(page.includes('1.2.3') && !page.includes('{version}'), language.code);
    assert.ok(fs.existsSync(path.join(SITE, 'src', 'img', language.pictures, 'klondike.svg')), language.code);
    assert.ok(LANGUAGES.every(({ name }) => page.includes(`>${name}</a>`)), language.code);
    assert.equal(page.match(/aria-current="page"/g).length, 1, language.code);
  }
});

test('a download page links to every file of the release and has no mark left', () => {
  for (const language of LANGUAGES) {
    const page = downloadPage(language, RELEASE);
    for (const { name, url } of linkedFiles(RELEASE)) {
      assert.ok(page.includes(`href="${url}"`), `${language.code}: ${name}`);
    }
    assert.ok(!/\{\w+\}|undefined/.test(page), language.code);
  }
});

test('the commands for Linux fit the files for both processors', () => {
  const page = downloadPage(LANGUAGES[0], RELEASE);
  for (const [tool, common, arm] of [['apt', '_amd64.deb', '_arm64.deb'], ['dnf', '-1.x86_64.rpm', '-1.aarch64.rpm']]) {
    const [, start, end] = page.match(new RegExp(`sudo ${tool} install \\./([^*<]+)\\*([^<]+)<`));
    for (const ending of [common, arm]) {
      const { name } = assetOf(RELEASE, ending);
      assert.ok(name.startsWith(start) && name.endsWith(end), name);
    }
  }
});

test('the download page has a label for each file', () => {
  const { download } = textOf('en');
  for (const [id, { install, portable }] of Object.entries(SYSTEMS)) {
    assert.equal(download[id].files_install.length, install.length, id);
    assert.equal(download[id].files_portable.length, portable.length, id);
  }
});

test('a release without a linked file, or with two for one link, is refused', () => {
  const [first, ...others] = linkedFiles(RELEASE);
  assert.throws(() => linkedFiles({ tagName: 'v1', assets: others }), /found 0/);
  assert.throws(() => assetOf({ tagName: 'v1', assets: [first, first] }, first.name), /found 2/);
});

/** A block of code with its fences. */
const BLOCK = /^(```\w*\n[^]*?^```)$/gm;

/** What a translation keeps: the headings, the links, the pictures without their folder, the keys and the code. */
function skeletonOf(markdown) {
  const all = (pattern) => [...markdown.matchAll(pattern)].map((match) => match[1]);
  return {
    headings: all(/^(#+) .*$/gm),
    anchors: all(/\{(#[\w-]+)\}$/gm),
    links: all(/(?<!!)\[[^\]]*\]\(([^)]+)\)/g).sort(),
    pictures: all(/!\[[^\]]*\]\([^)]*\/([^/)]+)\)/g),
    keys: all(/<kbd>(.*?)<\/kbd>/g).length,
    blocks: all(BLOCK),
    paths: [...markdown.replace(BLOCK, '').matchAll(/`([^`]+)`/g)]
      .map((match) => match[1])
      .filter((code) => /[\\/~]/.test(code))
      .sort(),
  };
}

test('every language has every written page, built like the English one', () => {
  const pages = ['accessibility.md', 'build.md', 'features.md', 'gallery.md', 'looks.md', 'questions.md'];
  const wanted = (process.env.SITE_LANGUAGES ?? '').split(',').filter(Boolean);
  for (const { code } of LANGUAGES.filter((language) => wanted.length === 0 || wanted.includes(language.code))) {
    assert.ok(hasText(code), `text/${code}.json is missing`);
    for (const page of pages) {
      const read = (folder) => fs.readFileSync(path.join(SITE, 'src', folder, page), 'utf8').replace(/\r\n/g, '\n');
      assert.deepEqual(skeletonOf(read(folderOf(code))), skeletonOf(read('')), `${code}: ${page}`);
    }
  }
});
