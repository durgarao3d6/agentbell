import { readdir, readFile, mkdir, writeFile } from 'node:fs/promises';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { marked } from 'marked';
import sanitize from 'sanitize-html';
const root = new URL('../docs/', import.meta.url);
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

const files = (await walk(fileURLToPath(root))).filter(p=>p.endsWith('.md') && (relative(fileURLToPath(root),p).startsWith('code'+(process.platform==='win32'?'\\':'/')) || relative(fileURLToPath(root),p).startsWith('learning'+(process.platform==='win32'?'\\':'/'))));
const chapters=[];
for(const file of files.sort()){
  const id=relative(fileURLToPath(root),file).replaceAll('\\','/');
  const source=await readFile(file,'utf8');
  const html=sanitize(marked.parse(source),{allowedTags:[...sanitize.defaults.allowedTags,'h1','h2','h3','pre','code','del'],allowedAttributes:{a:['href','title'],code:['class']},allowedSchemes:['https','http','mailto']});
  const heading = html.match(/<h1>([\s\S]*?)<\/h1>/)?.[1] ?? '';
  const title = visibleText(heading) || id;
  chapters.push({id,title,html,search:visibleText(html).toLowerCase()});
}
await mkdir(out,{recursive:true});
await writeFile(new URL('chapters.json',out),JSON.stringify(chapters));

console.log('Built '+chapters.length+' chapters');
