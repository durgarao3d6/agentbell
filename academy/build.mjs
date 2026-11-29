import { readdir, readFile, mkdir, writeFile } from 'node:fs/promises';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { marked } from 'marked';
import sanitize from 'sanitize-html';
const root = new URL('../docs/', import.meta.url);
const repoDocs = 'https://github.com/durgarao3d6/agentbell/blob/main/docs/';
const out = new URL('./public/', import.meta.url);
async function walk(dir) {
  const entries = await readdir(dir,{withFileTypes:true});
  return (await Promise.all(entries.map(e=>e.isDirectory()?walk(join(dir,e.name)):join(dir,e.name)))).flat();
}
// Extract visible text only, preserving word boundaries between block elements.
function visibleText(html) {
  const blocksSeparated = html.replace(/<\/?(?:p|h[1-6]|li|br|div|pre|tr|td|th|blockquote)\b[^>]*>/gi, ' ');
  const escaped = sanitize(blocksSeparated, {allowedTags: [], allowedAttributes: {}});
  const entities = {'&amp;': '&', '&lt;': '<', '&gt;': '>'};
  return escaped.replace(/&(?:amp|lt|gt);/g, entity => entities[entity]).replace(/\s+/g, ' ').trim();
}

const files = (await Promise.all(['code/', 'learning/'].map(folder =>
  walk(fileURLToPath(new URL(folder, root)))
))).flat().filter(file => file.endsWith('.md')).sort();
const ids = files.map(file => relative(fileURLToPath(root), file).replaceAll('\\', '/'));
const published = new Map(ids.map(id => [new URL(id, repoDocs).href, id]));
const chapters = [];

for (const [index, file] of files.entries()) {
  const id = ids[index];
  const source = await readFile(file, 'utf8');
  const html = sanitize(marked.parse(source), {
    allowedTags: [...sanitize.defaults.allowedTags, 'h1', 'h2', 'h3', 'pre', 'code', 'del'],
    allowedAttributes: {a: ['href', 'title'], code: ['class']},
    allowedSchemes: ['https', 'http', 'mailto'],
    transformTags: {
      a(tagName, attribs) {
        const href = attribs.href;
        if (href && !/^(?:[a-z][a-z\d+.-]*:|\/\/)/i.test(href)) {
          const target = URL.parse(href, new URL(id, repoDocs));
          const chapter = target && published.get(target.href);
          if (target) attribs.href = chapter ? '#' + encodeURIComponent(chapter) : target.href;
          else delete attribs.href;
        }
        return {tagName, attribs};
      }
    }
  });
  const heading = html.match(/<h1>([\s\S]*?)<\/h1>/)?.[1] ?? '';
  const title = visibleText(heading) || id;
  chapters.push({id,title,html,search:visibleText(html).toLowerCase()});
}
await mkdir(out,{recursive:true});
await writeFile(new URL('chapters.json',out),JSON.stringify(chapters));

console.log('Built '+chapters.length+' chapters');
