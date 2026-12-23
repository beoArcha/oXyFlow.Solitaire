'use strict';

const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { test } = require('node:test');
const { homePage } = require('./builder/home.js');
const { LANGUAGES, SITE, folderOf, hasText, textOf } = require('./builder/languages.js');
const { entriesOf, summaryOf } = require('./builder/summary.js');
const { pickLanguage, systemOf } = require('./site.js');

const OFFERED = LANGUAGES.map(({ code }) => code).filter((code) => code !== 'en');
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
    assert.ok(summaryOf(SUMMARY, code, 'Home').startsWith('# Summary\n\n[Home](index.md)\n'), code);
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
