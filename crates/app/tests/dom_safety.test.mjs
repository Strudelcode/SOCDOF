// Regression test for Ferroxyn round 2: stored or user-controlled values must stay text.
//
// Run from crates/app: node tests/dom_safety.test.mjs
// The real TypeScript modules are bundled with esbuild and executed against a small DOM shim.
// The test proves that `<img onerror=...>` in a product unit and in a stored desktop or window
// name becomes `textContent`; no HTML element is created and no innerHTML sink is called.

import assert from "node:assert/strict";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { build } from "esbuild";

let innerHtmlCalls = 0;

class FakeElement {
  constructor(tagName) {
    this.tagName = String(tagName).toUpperCase();
    this.children = [];
    this.parentNode = null;
    this.dataset = {};
    this.attributes = {};
    this.className = "";
    this.id = "";
    this.hidden = false;
    this.type = "";
    this.onclick = null;
    this.listeners = new Map();
    this.text = "";
    this.html = "";
  }

  set innerHTML(value) {
    innerHtmlCalls += 1;
    this.html = String(value);
  }

  get innerHTML() {
    return this.html;
  }

  set textContent(value) {
    this.text = value === null || value === undefined ? "" : String(value);
    this.children = [];
  }

  get textContent() {
    return this.text + this.children.map((child) => child.textContent).join("");
  }

  setAttribute(name, value) {
    this.attributes[name] = String(value);
    if (name === "class") this.className = String(value);
    if (name === "id") this.id = String(value);
  }

  getAttribute(name) {
    return Object.prototype.hasOwnProperty.call(this.attributes, name) ? this.attributes[name] : null;
  }

  append(...nodes) {
    for (const node of nodes) this.appendChild(node);
  }

  appendChild(node) {
    if (typeof node === "string") {
      this.text += node;
      return node;
    }
    node.parentNode = this;
    this.children.push(node);
    return node;
  }

  replaceChildren(...nodes) {
    this.children = [];
    this.text = "";
    this.append(...nodes);
  }

  addEventListener(type, handler) {
    this.listeners.set(type, handler);
  }

  querySelector(selector) {
    return this.querySelectorAll(selector)[0] ?? null;
  }

  querySelectorAll(selector) {
    const found = [];
    const visit = (node) => {
      for (const child of node.children) {
        if (matches(child, selector)) found.push(child);
        visit(child);
      }
    };
    visit(this);
    return found;
  }
}

function matches(element, selector) {
  const attr = /^\[([a-z0-9-]+)(?:="([^"]*)")?\]$/.exec(selector);
  if (!attr) return false;
  const [, name, value] = attr;
  const key = name.startsWith("data-")
    ? name.slice(5).replace(/-([a-z])/g, (_, letter) => letter.toUpperCase())
    : name;
  if (key in element.dataset) {
    return value === undefined || element.dataset[key] === value;
  }
  if (!(name in element.attributes)) return false;
  if (value === undefined) return true;
  return element.attributes[name] === value;
}

const byId = new Map();
const body = new FakeElement("body");

function register(element) {
  if (element.id) byId.set(element.id, element);
  return element;
}

const fakeDocument = {
  body,
  createElement(tag) {
    return register(new FakeElement(tag));
  },
  getElementById(id) {
    if (byId.has(id)) return byId.get(id);
    const stack = [...body.children];
    while (stack.length) {
      const node = stack.shift();
      if (node.id === id) return node;
      stack.push(...node.children);
    }
    return null;
  },
  querySelectorAll(selector) {
    return body.querySelectorAll(selector);
  },
};

const storage = new Map();
globalThis.document = fakeDocument;
globalThis.localStorage = {
  getItem: (key) => (storage.has(key) ? storage.get(key) : null),
  setItem: (key, value) => storage.set(key, String(value)),
  removeItem: (key) => storage.delete(key),
};
globalThis.window = {
  location: { reload() {} },
  addEventListener() {},
  setInterval() {
    return 1;
  },
  clearInterval() {},
};
Object.defineProperty(globalThis, "navigator", { value: { language: "de-DE" }, configurable: true });

const payload = '<img src=x onerror="window.__pwned=1">';
const root = resolve(import.meta.dirname, "..");
const ui = resolve(root, "ui/src");
const dir = mkdtempSync(join(tmpdir(), "socdof-dom-safety-"));
const bundle = join(dir, "dom_safety_bundle.mjs");

try {
  await build({
    stdin: {
      contents: `
        export { openTaskView, openLanguageModal } from ${JSON.stringify(join(ui, "workspace_tools.ts"))};
        export { makeStockLabel } from ${JSON.stringify(join(ui, "safe_fields.ts"))};
      `,
      resolveDir: root,
      loader: "ts",
    },
    bundle: true,
    format: "esm",
    platform: "node",
    outfile: bundle,
  });

  const { openTaskView, openLanguageModal, makeStockLabel } = await import(pathToFileURL(bundle).href);

  // 1. Product stock pill label: unit value appears as text, no element is parsed.
  innerHtmlCalls = 0;
  const label = makeStockLabel(4, payload);
  assert.equal(label.textContent, `4 ${payload}`);
  assert.equal(label.children.length, 0);
  assert.equal(innerHtmlCalls, 0);

  // 2. Task view: desktop and window names from localStorage / tab text stay text.
  storage.set("socdof.desktops", JSON.stringify([{ id: "desk-1", name: payload }]));
  storage.set("socdof.desktop.active", "desk-1");
  const tab = fakeDocument.createElement("button");
  tab.dataset.view = "dashboard";
  tab.textContent = payload;
  body.appendChild(tab);

  innerHtmlCalls = 0;
  openTaskView();
  const taskView = fakeDocument.getElementById("taskview-overlay");
  assert.ok(taskView, "task view overlay exists");
  assert.equal(taskView.hidden, false);
  assert.equal(innerHtmlCalls, 0, "task view renders without innerHTML");
  const texts = [];
  const tags = [];
  const stack = [...taskView.children];
  while (stack.length) {
    const node = stack.shift();
    tags.push(node.tagName);
    if (node.textContent.includes("<img")) texts.push(node.textContent);
    stack.push(...node.children);
  }
  assert.ok(texts.some((text) => text === payload), "desktop name is rendered as text");
  assert.ok(tags.includes("STRONG"), "desktop and window labels are real elements");
  assert.ok(!tags.includes("IMG"), "no injected img element");
  assert.equal(globalThis.window.__pwned, undefined);

  // 3. Language dialog: no innerHTML sink, real buttons with text labels.
  innerHtmlCalls = 0;
  openLanguageModal();
  const language = fakeDocument.getElementById("language-overlay");
  assert.ok(language, "language overlay exists");
  assert.equal(language.hidden, false);
  assert.equal(innerHtmlCalls, 0, "language dialog renders without innerHTML");
  const buttons = language.querySelectorAll("[data-language]");
  assert.equal(buttons.length, 4);
  assert.ok(buttons.some((button) => button.textContent.includes("Deutsch")));

  console.log("dom safety OK: malicious values stay text, no innerHTML sink");
} finally {
  rmSync(dir, { recursive: true, force: true });
}
