#!/usr/bin/env node
// Liest STATUS.md und TODO.md und schreibt daraus das kleine Statusfenster.
// Bewusst ohne Abhängigkeiten: nur Node-Grundfunktionen.
import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '..');

function read(name) {
  const file = path.join(root, name);
  if (!existsSync(file)) return '';
  return readFileSync(file, 'utf8');
}

const status = read('STATUS.md');
if (!status) {
  console.error('STATUS.md wurde nicht gefunden.');
  process.exit(1);
}

const data = {
  title: 'Mein Projekt',
  mainTopic: '',
  flash: '',
  stand: '',
  subtasks: [],
  tasks: [],
  history: [],
};

const parseTask = (line) => {
  const task = /^-\s+\[(.)\]\s*(.*)$/.exec(line);
  if (!task) return null;
  return { state: task[1], text: task[2] };
};

let section = '';
for (const raw of status.split(/\r?\n/)) {
  const line = raw.trim();
  if (!line) continue;
  const project = /^#\s+Projekt:\s*(.+)$/i.exec(line);
  if (project) {
    data.title = project[1].trim();
    continue;
  }
  const heading = /^##\s+(.+)$/.exec(line);
  if (heading) {
    section = heading[1].trim().toLowerCase();
    continue;
  }
  if (section.startsWith('hauptthema')) {
    data.mainTopic = data.mainTopic ? `${data.mainTopic} ${line}` : line;
  } else if (section.startsWith('gerade')) {
    data.flash = data.flash ? `${data.flash} ${line}` : line;
    section = 'gerade';
  } else if (section.startsWith('unterpunkte')) {
    const task = parseTask(line);
    if (task) data.subtasks.push(task);
  } else if (section.startsWith('aufgaben')) {
    const task = parseTask(line);
    if (task) data.tasks.push({ ...task, group: '' });
  } else if (section.startsWith('stand')) {
    data.stand = data.stand ? `${data.stand}\n${line}` : line;
  } else if (section.startsWith('verlauf')) {
    const entry = /^-\s+(.*)$/.exec(line);
    if (entry) data.history.push(entry[1]);
  }
}

// Die Aufgabenliste im Projektordner wird mitgelesen, damit beide Listen gleich bleiben.
const todo = read('TODO.md');
let todoGroup = '';
for (const raw of todo.split(/\r?\n/)) {
  const line = raw.trim();
  if (!line) continue;
  const heading = /^##\s+(.+)$/.exec(line);
  if (heading) {
    todoGroup = heading[1].trim();
    continue;
  }
  const task = parseTask(line);
  if (!task) continue;
  const seen = data.tasks.some(
    (known) => known.text.toLowerCase() === task.text.toLowerCase(),
  );
  if (!seen) data.tasks.push({ ...task, group: todoGroup });
}

data.history = data.history.slice(0, 15);
data.updated = new Date().toLocaleString('de-DE', {
  day: '2-digit',
  month: '2-digit',
  hour: '2-digit',
  minute: '2-digit',
});

// Das Fenster ist eine einzelne Datei: die Vorschau liefert nur die HTML-Datei aus, keine
// Nachbardateien. Darum werden die Daten direkt in die Seite geschrieben.
const template = readFileSync(path.join(here, 'template.html'), 'utf8');
const page = template.replace('/*__STATUS_DATA__*/', JSON.stringify(data, null, 2));
writeFileSync(path.join(here, 'index.html'), page, 'utf8');
console.log('Statusfenster aktualisiert.');
