// Ctagapult: Ctrl+click without a language server or an index.
//
// A variable leads to the nearest declaration above it that is still in scope, which the patterns
// below find in the file itself. For the rest, such as functions, types and fields, ripgrep finds
// the files with the word in them, and ctags parses only those. Of several definitions, the one that
// best fits what stands around the word wins.

const vscode = require('vscode');
const fs = require('fs');
const path = require('path');
const { execFile } = require('child_process');

const BUILT_IN = /^(java|type)script|^(jsonc?|markdown|plaintext|log)$/; // VS Code does JavaScript and TypeScript itself
const HASH = /^(python|shellscript|ruby|yaml|toml|perl|r)$/; // "# comment", and "word = value" declares
const TYPE_FIRST = /^(java|jsp|groovy|csharp|c|cpp|dart|php)$/; // "Type word", not "word Type"
const TYPE = /^(class|interface|enum|struct|trait|type|typedef|t?alias|record)$/; // what ctags calls a type

// Strings and comments.
const TEXT = /"(?:[^"\\]|\\[^])*"|'(?:[^'\\\n]|\\[^\n]{1,8}?)'|`[^`]*`|\/\/.*|\/\*[^]*?\*\//g;
const TEXT_HASH = /"""[^]*?"""|'''[^]*?'''|"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'|(?<!\S)#.*/g;
const TEXT_JSP = /"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)'|\/\/.*|\/\*[^]*?\*\//g; // HTML has lone apostrophes

// A block that is closed, with its parameters: out of scope. The brackets in "let Some(x) =", "|(a, b)|"
// and "for (a, b) in" declare something, so they do not count.
const CLOSED = /(?:(?:\([^(){}]*\)(?:\s*throws\b)?(?:[^(){};=\n]|=>)*)?\{[^{}]*\}|\([^(){}]*\)(?![^;{}]*\{))(?!\)*\s*(?:=|\||in\b))/g;
const blank = text => text.replace(/[^\n]/g, ' '); // so that the rest stays where it is

const KEYWORD = '(?:return|throw|else|case|new|in|of|is|as|and|or|not|instanceof|typeof|delete|await|yield|import|use|package'
  + '|extends|implements|throws|final|static|public|private|protected|abstract|mut|move|ref)';

// The code up to the cursor and a bit more, with strings, comments and what is out of scope blanked.
function inScope(text, lang, cursor) {
  const code = text.replace(HASH.test(lang) ? TEXT_HASH : lang === 'jsp' ? TEXT_JSP : TEXT, blank);
  let visible = code.slice(0, cursor);
  if (!HASH.test(lang)) for (let last; last !== visible;) visible = (last = visible).replace(CLOSED, blank);
  return visible + code.slice(cursor, cursor + 200);
}

// Where the variable with that name is declared, if this file has one.
function variable(text, visible, lang, cursor, word) {
  const bean = lang === 'jsp' && new RegExp(`<jsp:useBean\\b[^>]*\\bid="(?=${word}")`).exec(text);
  if (bean) return bean.index + bean[0].length;
  const re = String.raw, w = re`(?<![\w$.])${word.replace(/\$/g, '\\$&')}(?![\w$])`;
  const patterns = [
    re`\b(?:let|const|var|val|local|static|type)\s+(?:mut\s+)?(?:\w+\s*,\s*)*${w}`, // let word   local a, word
    re`\b(?:let|const|var)\s+(?:\w+(?:(?:\.|::)\w+)*\s*)?[({[][^=;]*?${w}[^=;]*?[)}\]]\s*(?::[^=;]*)?=(?!=)`, // let Some(word) =
    re`\bfor\b[^{};]{0,80}?${w}[^{};]{0,80}?\s(?:in|of)\b`, // for (a, word) in
    re`\b(?:function|def)\b[^(){}]*\([^(){}]*?${w}`, // function f(a, word)
    re`\bcatch\s*\(\s*${w}\s*\)`, // catch (word)
    re`(?<!\|)\|(?!\|)[^|{};\n]*?(?<!:\s*&?)${w}[^|{};\n]*\|`, // |word|
    re`(?<!:\s*)${w}(?:(?:\s*,\s*[\w.]+)*,?(?:\s*[)}\]]+)?|[\w ,.()]*\))\s+[-=]>`, // word ->   Err(word) =>   (Some(word), true) =>
    re`[(,]\s*\([^()]*?${w}[^()]*\)\s*:(?!:)`, // f((a, word): (A, B))
    re`${w}[\w ,]*:=`, // word, err :=
  ];
  if (TYPE_FIRST.test(lang)) patterns.unshift( // Type word =   Type a, word;
    re`(?<![\w$.])(?!${KEYWORD}\s)[\w$.]+(?:<[^;(){}]*>)?[\[\].]*[ \t]+(?:[\w$]+(?:\s*=[^;,(){}]*)?,\s*)*${w}\s*(?=[;:,)\[]|=(?!=))`);
  else patterns.push(
    re`\((?:[^(){}?]|\([^(){}]*\))*?${w}\s*:(?!:)`, // f(word: Type)
    re`[(,]\s*${w}(?:\s*,\s*(?!${KEYWORD}\s)\w+)*\s+(?!${KEYWORD}\s)(?:[\w*.\[\]]+\s*[,)]|func\(|map\[|chan\b|<-)`); // f(word, b Type)
  if (HASH.test(lang)) patterns.push(
    re`^[ \t]*(?:\w+,\s*)*${w}\s*(?:,[\w, ]*|:[^=\n]+)?=(?!=)`, // word =   a, word =   word: Type =
    re`^[ \t]*(?:from\b.*)?import\b.*${w}`, re`\bas\s+${w}`); // import word   as word

  const name = new RegExp(`${w}(?![^]*${w})`);
  return [...visible.matchAll(new RegExp(patterns.join('|'), 'gm'))].map(match => match.index + match[0].search(name))
    // In "let x = x.y" the x on the right is an older one.
    .filter(at => at <= cursor && !/^[^=;\n{]*=(?![=>]|.*&&)[^=;\n{|]*$/.test(visible.slice(at + word.length, cursor))).at(-1);
}

// The type a variable is declared with: "Type a", "a: Type", "a *Type", "a := NewType(" or, in JSP, id="a" class="Type".
const typeAt = (text, lang, at) => (TYPE_FIRST.test(lang)
  ? /([\w$]+)(?:<[^;(){}]*>)?[\[\].]*\s+$/.exec(text.slice(Math.max(0, at - 200), at)) ?? /^\w+"[^>]*\bclass="[\w.]*?(\w+)"/.exec(text.slice(at, at + 300))
  : /^[\w$]+\s*(?::=?|=)?\s*(?:[&*\s]|\[\]|mut\b)*(?:[a-z_]\w*(?:\.|::))*(?:New)?([A-Z]\w*)/.exec(text.slice(at, at + 200)))?.[1];

const NEEDS = { rg: 'ripgrep', ctags: 'Universal Ctags' };
// Without a cwd, since Windows looks there for the program before it looks on PATH.
const run = (program, args, input = '') => new Promise(resolve => {
  const child = execFile(program, args, { maxBuffer: 1 << 28 }, (error, output) => {
    // macOS has a ctags of its own, which fails on these arguments.
    if (error?.code === 'ENOENT' || (error && program === 'ctags'))
      vscode.window.showErrorMessage(`Ctagapult needs ${NEEDS[program]}. Install it so that "${program}" is on your PATH.`);
    resolve(output || '');
  });
  child.stdin.on('error', () => {}).end(input);
});

const location = (file, line, column, word) =>
  new vscode.Location(vscode.Uri.file(file), new vscode.Range(line, column, line, column + word.length));

// The file that "mod word;" stands for in a Rust file.
function moduleFile(file, word) {
  const base = /^(?:mod|main|lib)\.rs$/.test(path.basename(file)) ? path.dirname(file) : file.slice(0, -3);
  return [path.join(base, word + '.rs'), path.join(base, word, 'mod.rs')].find(it => fs.existsSync(it));
}

// Everything else the word is the name of, in the files that match the glob.
async function definitions(root, glob, word) {
  const files = await run('rg', ['-lwF', '-g', glob, '--', word, root]);
  const tags = await run('ctags', ['--options=NONE', '-L-', '-f-', '--fields=+nK'], files);
  // Rust's "impl Word" only names what is elsewhere.
  return tags.split('\n').filter(tag => tag.startsWith(word + '\t') && !/\timplementation\t/.test(tag)).map(tag => {
    const [, name, text, kind, fields] = /^[^\t]*\t([^\t]*)\t(.*);"\t([^\t]*)(.*)/.exec(tag), file = path.resolve(name);
    const module = /\bmod \w+;/.test(text) && moduleFile(file, word);
    if (module) return { file, kind, at: location(module, 0, 0, '') };
    const scope = /\t(?:class|interface|enum|struct|implementation|trait|type):([^\t<]*)/.exec(fields)?.[1].split(/\W+/).pop();
    return { file, kind, scope, at: location(file, /\tline:(\d+)/.exec(fields)[1] - 1, Math.max(0, text.indexOf(word) - 2), word) };
  });
}

// The repository a file is in. It need not be the open folder: "code --goto file" opens any file in the last window.
const repository = folder => fs.existsSync(path.join(folder, '.git')) ? folder
  : folder === path.dirname(folder) ? undefined : repository(path.dirname(folder));

async function provideDefinition(doc, position) {
  const range = doc.getWordRangeAtPosition(position, /[\w$]+/), lang = doc.languageId;
  if (!range || BUILT_IN.test(lang)) return;
  const file = doc.fileName, folder = path.dirname(file), word = doc.getText(range), text = doc.getText();
  const cursor = doc.offsetAt(range.start), before = text.slice(0, cursor), after = text.slice(cursor + word.length);
  const here = at => { const { line, character } = doc.positionAt(at); return location(file, line, character, word); };

  // In "a.word" it is a that may be a variable, in "a::word" it is not. A comment on the line above can end with a period too.
  const [link = '', a] = /([\w$]+)\s*(?:\.|::|->)\s*$/.exec(before.slice(-200).replace(/(?:\/\/|#).*\n/g, '')) ?? [];
  const visible = inScope(text, lang, cursor);
  const declared = /::/.test(link) ? undefined : variable(text, visible, lang, cursor - link.length, a ?? word), isVariable = declared !== undefined;
  const isLocal = isVariable && !a && /^[a-z_$]/.test(word);
  const isKey = lang === 'go' && /^\s*:(?!=)/.test(after) && !/\bcase\b.*$/.test(before.slice(-200)); // Thing{word: 1}
  const isCall = /^\s*\(/.test(after), isOther = TYPE_FIRST.test(lang) || HASH.test(lang) ? isCall : /^(?:!\s*\(|::)/.test(after);
  if (isLocal && !isKey && !isOther) return here(declared);

  const module = lang === 'rust' && /\bmod\s+$/.test(before.slice(-50)) && moduleFile(file, word);
  if (module) return location(module, 0, 0, '');
  const root = repository(folder) ?? vscode.workspace.getWorkspaceFolder(doc.uri)?.uri.fsPath;
  if (!root) return;
  let found = await definitions(root, lang === 'jsp' ? '*.{java,js,jsp,tag}' : '*' + path.extname(file), word);
  const prefer = wanted => { const kept = found.filter(wanted); if (kept.length) found = kept; };

  const isMember = isKey || (a && (isVariable || /^(?:this|self|Self|super)$/.test(a)));
  if (lang === 'go' && isMember && !found.some(it => it.file === file)) { // ctags leaves out structs without a name
    const field = [...before.matchAll(new RegExp(String.raw`\bstruct\s*\{(?:[^{}]|\{\})*?(?<![\w.])${word}(?=[\w, ]*[ \t]+[\w*\[(])`, 'g'))].at(-1);
    if (field) return here(field.index + field[0].length - word.length);
  }
  prefer(it => it.file === file && it.at.range.contains(position)); // a click on a definition stays there
  const type = isKey ? [...visible.slice(0, cursor).matchAll(/(\w+)\{/g)].at(-1)?.[1] : a && ((isVariable && typeAt(text, lang, declared)) || a);
  if (isKey && isLocal && !found.some(it => it.scope === type)) return here(declared);
  if (type) prefer(it => it.scope === type);
  if (a) prefer(it => [path.parse(it.file).name, path.basename(path.dirname(it.file))].includes(a)); // module.word
  const named = type ?? word;
  if (TYPE_FIRST.test(lang) && /^[A-Z]/.test(named)) { // of several with that name, the one in the package that this file imports
    const packages = [...text.matchAll(new RegExp(`([\\w.]+)\\.(?:${named}\\b|\\*)`, 'g'))].map(it => path.sep + path.join(...it[1].split('.')) + path.sep);
    prefer(it => packages.some(folder => it.file.includes(folder)));
  }
  prefer(it => !it.scope === !isMember);
  if (/^[A-Z]/.test(word) && !isMember) prefer(it => TYPE.test(it.kind)); // a class rather than its constructors
  prefer(it => /func|method/i.test(it.kind) === isCall);
  prefer(it => path.dirname(it.file) === folder);
  prefer(it => it.file === file);
  return found.length ? found.map(it => it.at) : isLocal ? here(declared) : undefined;
}

exports.activate = context => context.subscriptions.push(
  vscode.languages.registerDefinitionProvider({ scheme: 'file' }, { provideDefinition }));
