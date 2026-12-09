'use strict';

// The link check of the player site and the wiki: every relative link and every
// fragment must resolve. Run as:
//   node docs/site/check-links.js --html docs/site/book
//   node docs/site/check-links.js --markdown README.md docs/wiki
// The HTML mode reads the built mdBook output, so a fragment is checked against
// the ids mdBook actually emitted. The Markdown mode checks headings with the
// GitHub slug rules, because the wiki is rendered by GitHub.

const fs = require('node:fs');
const path = require('node:path');

const USAGE =
  'usage: node docs/site/check-links.js --html <built site dir> | --markdown <file or dir>...';
const LINK = /(?:href|src)="([^"]+)"/g;
const INLINE_LINK = /\]\(([^)]*)\)/g;
const DEFINITION_LINK = /^\s*\[[^\]]+\]:\s*(.*)$/;
const HEADING = /^(#{1,6})\s+(.*?)\s*#*\s*$/;
const FENCE = /^\s*(```|~~~)/;
const SCHEME = /^[a-z][a-z0-9+.-]*:/i;
const PLACEHOLDERS = ['{{', 'RELEASE_URL'];
const ID = /\s(?:id|name)="([^"]+)"/g;
const HTML_FILE = '.html';
const MARKDOWN_FILE = '.md';
const idsCache = new Map();

function main(argv) {
  const options = parseArguments(argv);
  const errors = [];
  if (options.htmlRoot) {
    errors.push(...checkHtml(options.htmlRoot));
  }
  for (const entry of options.markdownRoots) {
    errors.push(...checkMarkdown(entry));
  }
  if (errors.length > 0) {
    for (const error of errors) {
      console.error(`::error file=${error.file}${error.line ? `,line=${error.line}` : ''}::${error.message}`);
    }
    console.error(`links: ${errors.length} problem(s) found`);
    process.exitCode = 1;
  } else {
    console.log('links: all checks passed');
  }
}

function parseArguments(argv) {
  const options = { htmlRoot: null, markdownRoots: [] };
  for (let index = 0; index < argv.length; index += 1) {
    const argument = argv[index];
    if (argument === '--html' && argv[index + 1]) {
      options.htmlRoot = argv[index + 1];
      index += 1;
    } else if (argument === '--markdown') {
      const before = options.markdownRoots.length;
      while (index + 1 < argv.length && !argv[index + 1].startsWith('--')) {
        options.markdownRoots.push(argv[index + 1]);
        index += 1;
      }
      if (options.markdownRoots.length === before) {
        fail(USAGE);
      }
    } else {
      fail(USAGE);
    }
  }
  if (options.htmlRoot === null && options.markdownRoots.length === 0) {
    fail(USAGE);
  }
  return options;
}

function checkHtml(root) {
  if (!isDirectory(root)) {
    return [{ file: root, message: 'the built site directory does not exist; run mdbook build first' }];
  }
  const boundary = path.resolve(root);
  const errors = [];
  for (const file of filesWithSuffix(root, HTML_FILE)) {
    const text = fs.readFileSync(file, 'utf8');
    for (const match of text.matchAll(LINK)) {
      errors.push(...targetErrors(boundary, file, lineAt(text, match.index), decodeHtml(match[1])));
    }
  }
  return errors;
}

function checkMarkdown(entry) {
  if (!fs.existsSync(entry)) {
    return [{ file: entry, message: 'the Markdown path does not exist' }];
  }
  const boundary = path.resolve('.');
  const errors = [];
  for (const file of markdownFiles(entry)) {
    const text = fs.readFileSync(file, 'utf8');
    for (const [line, raw] of markdownLinks(text)) {
      errors.push(...targetErrors(boundary, file, line, raw));
    }
  }
  return errors;
}

function targetErrors(boundary, file, line, raw) {
  const link = raw.trim();
  if (link === '' || PLACEHOLDERS.some((placeholder) => link.includes(placeholder))) {
    return [];
  }
  if (SCHEME.test(link) || link.startsWith('//') || link.startsWith('/')) {
    return [];
  }
  const hash = link.indexOf('#');
  const withoutFragment = hash === -1 ? link : link.slice(0, hash);
  const pathPart = withoutFragment.split('?')[0];
  const fragment = hash === -1 ? '' : decodePercent(link.slice(hash + 1));
  const target = pathPart === '' ? path.resolve(file) : path.resolve(path.dirname(file), decodePercent(pathPart));
  if (!isInside(boundary, target)) {
    return [{ file, line, message: `broken link '${link}' (it leaves '${display(boundary) || '.'}')` }];
  }
  if (!fs.existsSync(target)) {
    return [{ file, line, message: `broken link '${link}' (target '${display(target)}' does not exist)` }];
  }
  if (fragment === '' || fragment.toLowerCase().startsWith(':~:text=')) {
    return [];
  }
  const suffix = path.extname(target).toLowerCase();
  if (!isFile(target) || (suffix !== HTML_FILE && suffix !== MARKDOWN_FILE)) {
    return [];
  }
  const ids = idsOf(target, suffix);
  if (!ids.has(fragment)) {
    return [{ file, line, message: `broken fragment '#${fragment}' ('${display(target)}' has no such id)` }];
  }
  return [];
}

function idsOf(file, suffix) {
  if (!idsCache.has(file)) {
    idsCache.set(file, suffix === HTML_FILE ? htmlIds(file) : markdownIds(file));
  }
  return idsCache.get(file);
}

function htmlIds(file) {
  const ids = new Set();
  const text = fs.readFileSync(file, 'utf8');
  for (const match of text.matchAll(ID)) {
    ids.add(decodeHtml(match[1]));
  }
  return ids;
}

function markdownIds(file) {
  const ids = new Set();
  const counts = new Map();
  let fenced = false;
  for (const line of fs.readFileSync(file, 'utf8').split(/\r?\n/)) {
    if (FENCE.test(line)) {
      fenced = !fenced;
      continue;
    }
    const match = fenced ? null : line.match(HEADING);
    if (!match) {
      continue;
    }
    const base = githubSlug(match[2]);
    const count = counts.get(base) || 0;
    ids.add(count === 0 ? base : `${base}-${count}`);
    counts.set(base, count + 1);
  }
  return ids;
}

function githubSlug(heading) {
  return heading
    .replace(/<[^>]+>/g, '')
    .replace(/!\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/`([^`]*)`/g, '$1')
    .toLowerCase()
    .replace(/[^\p{L}\p{N}\s_-]/gu, '')
    .trim()
    .replace(/\s+/g, '-');
}

function markdownLinks(text) {
  const links = [];
  let fenced = false;
  text.split(/\r?\n/).forEach((line, index) => {
    if (FENCE.test(line)) {
      fenced = !fenced;
      return;
    }
    if (fenced) {
      return;
    }
    const stripped = stripCodeSpans(line);
    for (const match of stripped.matchAll(INLINE_LINK)) {
      links.push([index + 1, cleanTarget(match[1])]);
    }
    const definition = stripped.match(DEFINITION_LINK);
    if (definition) {
      links.push([index + 1, cleanTarget(definition[1])]);
    }
  });
  return links;
}

function stripCodeSpans(line) {
  return line
    .split('`')
    .filter((_, index) => index % 2 === 0)
    .join('');
}

function cleanTarget(raw) {
  const trimmed = raw.trim();
  if (trimmed.startsWith('<')) {
    const end = trimmed.indexOf('>');
    return end === -1 ? trimmed.slice(1) : trimmed.slice(1, end);
  }
  return trimmed.split(/\s+/)[0];
}

function markdownFiles(entry) {
  if (isFile(entry)) {
    return entry.toLowerCase().endsWith(MARKDOWN_FILE) ? [entry] : [];
  }
  return filesWithSuffix(entry, MARKDOWN_FILE);
}

function filesWithSuffix(directory, suffix) {
  return fs
    .readdirSync(directory, { withFileTypes: true })
    .sort((left, right) => left.name.localeCompare(right.name))
    .flatMap((entry) => {
      const child = path.join(directory, entry.name);
      if (entry.isDirectory()) {
        return filesWithSuffix(child, suffix);
      }
      return entry.isFile() && entry.name.toLowerCase().endsWith(suffix) ? [child] : [];
    });
}

function decodePercent(value) {
  try {
    return decodeURIComponent(value);
  } catch {
    return value;
  }
}

function decodeHtml(value) {
  return value
    .replace(/&quot;/g, '"')
    .replace(/&#39;/g, "'")
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&amp;/g, '&');
}

function lineAt(text, index) {
  let line = 1;
  for (let position = 0; position < index; position += 1) {
    if (text.charCodeAt(position) === 10) {
      line += 1;
    }
  }
  return line;
}

function display(file) {
  return path.relative(process.cwd(), file).split(path.sep).join('/');
}

function isInside(boundary, target) {
  const relative = path.relative(boundary, target);
  return relative === '' || (!relative.startsWith('..') && !path.isAbsolute(relative));
}

function isFile(file) {
  try {
    return fs.statSync(file).isFile();
  } catch {
    return false;
  }
}

function isDirectory(directory) {
  try {
    return fs.statSync(directory).isDirectory();
  } catch {
    return false;
  }
}

function fail(message) {
  console.error(message);
  process.exit(2);
}

main(process.argv.slice(2));
