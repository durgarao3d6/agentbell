import { readdir, readFile, mkdir, writeFile, copyFile } from 'node:fs/promises';
import { join, relative } from 'node:path';
import { marked } from 'marked';
import sanitize from 'sanitize-html';
const root = new URL('../docs/', import.meta.url);
const out = new URL('./dist/', import.meta.url);
async function walk(dir) {
  const entries = await readdir(dir,{withFileTypes:true});
  return (await Promise.all(entries.map(e=>e.isDirectory()?walk(join(dir,e.name)):join(dir,e.name)))).flat();
}
const files = (await walk(root.pathname.replace(/^\/(?=[A-Za-z]:)/,''))).filter(p=>p.endsWith('.md'));
const chapters=[];
for(const file of files.sort()){
  const id=relative(root.pathname.replace(/^\/(?=[A-Za-z]:)/,''),file).replaceAll('\\','/');
  const source=await readFile(file,'utf8');
  const title=source.match(/^#\s+(.+)$/m)?.[1]??id;
  const html=sanitize(marked.parse(source),{allowedTags:[...sanitize.defaults.allowedTags,'h1','h2','h3','pre','code','del'],allowedAttributes:{a:['href','title'],code:['class']},allowedSchemes:['https','http','mailto']});
  chapters.push({id,title,html,search:source.toLowerCase()});
}
await mkdir(out,{recursive:true});
await writeFile(new URL('chapters.json',out),JSON.stringify(chapters));
for(const name of ['index.html','app.js','style.css']) await copyFile(new URL(name,import.meta.url),new URL(name,out));
console.log('Built '+chapters.length+' chapters');
