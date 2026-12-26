'use strict';

const DESCRIPTION_LENGTH = 160;
const CJK_DESCRIPTION_LENGTH = 80;
const MIN_DESCRIPTION_LENGTH = 30;
const CJK_MIN_DESCRIPTION_LENGTH = 15;
const CJK_LANGUAGES = new Set(['zh', 'ja']);

function decodeEntities(value) {
  return value
    .replace(/&#x([0-9a-f]+);/gi, (_, hex) => String.fromCodePoint(Number.parseInt(hex, 16)))
    .replace(/&#(\d+);/g, (_, number) => String.fromCodePoint(Number.parseInt(number, 10)))
    .replace(/&quot;/g, '"')
    .replace(/&#39;/g, "'")
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&nbsp;/g, ' ')
    .replace(/&amp;/g, '&');
}

function plainText(html) {
  return decodeEntities(html.replace(/<[^>]*>/g, '')).replace(/\s+/g, ' ').trim();
}

function limitFor(code) {
  return CJK_LANGUAGES.has(code) ? CJK_DESCRIPTION_LENGTH : DESCRIPTION_LENGTH;
}

function minimumLengthFor(code) {
  return CJK_LANGUAGES.has(code) ? CJK_MIN_DESCRIPTION_LENGTH : MIN_DESCRIPTION_LENGTH;
}

function shorten(text, code) {
  const limit = limitFor(code);
  if (text.length <= limit) {
    return text;
  }
  const ends = [];
  for (let index = 0; index < text.length; index += 1) {
    const character = text[index];
    if (!'.!?。！？'.includes(character)) {
      continue;
    }
    let next = index + 1;
    while (next < text.length && '"\'”’»)]'.includes(text[next])) {
      next += 1;
    }
    if ('。！？'.includes(character) || next === text.length || /\s/.test(text[next])) {
      ends.push(next);
    }
  }
  const fitting = ends.filter((end) => end <= limit);
  if (fitting.length > 0) {
    return text.slice(0, fitting[fitting.length - 1]).trim();
  }
  const cut = text.slice(0, limit - 1);
  const space = cut.lastIndexOf(' ');
  return `${(space > 0 ? cut.slice(0, space) : cut).trim()}…`;
}

function mainHtml(html) {
  const match = html.match(/<main[^>]*>([\s\S]*?)<\/main>/i);
  return match ? match[1] : html;
}

function paragraphsOf(html) {
  return [...mainHtml(html).matchAll(/<p(?:\s[^>]*)?>([\s\S]*?)<\/p>/gi)].map((match) => plainText(match[1]));
}

function listItemsOf(html) {
  return [...mainHtml(html).matchAll(/<li(?:\s[^>]*)?>([\s\S]*?)<\/li>/gi)]
    .map((match) => plainText(match[1]))
    .filter(Boolean);
}

function headingsOf(html) {
  return [...mainHtml(html).matchAll(/<h([12])[^>]*>([\s\S]*?)<\/h\1>/gi)]
    .map((match) => ({ level: Number(match[1]), text: plainText(match[2]) }))
    .filter((heading) => heading.text);
}

function unique(description, used, code) {
  if (!description || used.has(description)) {
    throw new Error(`no unique description for ${code}`);
  }
  used.add(description);
  return description;
}

function rulesDescription(html, code) {
  const title = headingsOf(html).find((heading) => heading.level === 1)?.text ?? '';
  const goal = paragraphsOf(html).find((paragraph) => paragraph.length >= minimumLengthFor(code)) ?? '';
  return shorten(title && goal ? `${title}: ${goal}` : title || goal, code);
}

function headingsDescription(html, code) {
  const headings = headingsOf(html);
  const title = headings.find((heading) => heading.level === 1)?.text ?? headings[0]?.text ?? '';
  const sections = headings.filter((heading) => heading.level === 2).map((heading) => heading.text);
  if (!title || sections.length === 0) {
    return title;
  }
  const limit = limitFor(code);
  let text = `${title}: ${sections[0]}`;
  for (const section of sections.slice(1)) {
    const next = `${text}, ${section}`;
    if (next.length > limit) {
      break;
    }
    text = next;
  }
  return shorten(text, code);
}

function listDescription(items, code) {
  let joined = '';
  for (const item of items) {
    const separator = joined ? (/[.!?。！？]$/.test(joined) ? ' ' : '; ') : '';
    const next = `${joined}${separator}${item}`;
    if (next.length > limitFor(code)) {
      break;
    }
    joined = next;
  }
  return joined || (items[0] ? shorten(items[0], code) : '');
}

function descriptionFromHtml(html, code, page, used) {
  if (page.startsWith('rules/')) {
    return unique(rulesDescription(html, code), used, code);
  }
  if (page === 'controls.html' || page === 'questions.html') {
    return unique(shorten(headingsDescription(html, code), code), used, code);
  }
  const minimum = minimumLengthFor(code);
  for (const paragraph of paragraphsOf(html)) {
    if (paragraph.length < minimum) {
      continue;
    }
    const description = shorten(paragraph, code);
    if (!used.has(description)) {
      used.add(description);
      return description;
    }
  }
  return unique(listDescription(listItemsOf(html), code), used, code);
}

module.exports = { descriptionFromHtml, plainText };
