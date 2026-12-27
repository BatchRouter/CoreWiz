import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { createContext, runInContext } from "node:vm";

const source = readFileSync(new URL("./wiz-analytics.js", import.meta.url), "utf8");
const measurementId = "G-FAKE123456";
const choiceKey = "wiz.analytics.choice.v1";
const disableFlag = `ga-disable-${measurementId}`;
const origin = "https://batchrouter.github.io";

class EventTarget {
  listeners = new Map();

  addEventListener(name, callback, options) {
    const listeners = this.listeners.get(name) ?? [];
    listeners.push({ callback, once: options?.once });
    this.listeners.set(name, listeners);
  }

  emit(name, event = {}) {
    for (const listener of this.listeners.get(name) ?? []) listener.callback(event);
    this.listeners.set(name, (this.listeners.get(name) ?? []).filter(listener => !listener.once));
  }
}

class Element extends EventTarget {
  children = [];
  dataset = {};
  attributes = new Map();
  hidden = false;
  open = false;

  constructor(tagName, document) {
    super();
    this.tagName = tagName;
    this.document = document;
  }

  append(...children) {
    for (const child of children) child.parentElement = this;
    this.children.push(...children);
  }

  setAttribute(name, value) {
    this.attributes.set(name, value);
  }

  getAttribute(name) {
    return this.attributes.get(name) ?? null;
  }

  matches(selector) {
    if (selector === "a[href]") return this.tagName === "a" && this.attributes.has("href");
    if (selector === "button[data-wiz-install-copy]") {
      return this.tagName === "button" && Object.hasOwn(this.dataset, "wizInstallCopy");
    }
    return false;
  }

  closest(selector) {
    return this.matches(selector) ? this : this.parentElement?.closest(selector);
  }

  focus() {
    this.document.activeElement = this;
  }

  showModal() {
    this.open = true;
  }

  close() {
    this.open = false;
  }

  findClass(name) {
    if (this.className?.split(" ").includes(name)) return this;
    return this.children.map(child => child.findClass(name)).find(Boolean);
  }
}

function environment({
  href = `${origin}/StartWiz/`,
  id = measurementId,
  navigatorOptions = {},
  doNotTrack,
  storedChoice,
  blockedStorage = false,
  blockedWrites = false,
  cookies = "",
} = {}) {
  const document = new EventTarget();
  document.createElement = tag => new Element(tag, document);
  document.body = document.createElement("body");
  document.head = document.createElement("head");
  document.currentScript = { dataset: { measurementId: id } };
  document.title = "private document title";
  document.referrer = "https://outside.example/sensitive?q=secret";
  const footer = document.createElement("footer");
  document.body.append(footer);
  document.querySelector = selector => selector === "footer" ? footer : null;
  const cookieWrites = [];
  Object.defineProperty(document, "cookie", {
    get: () => cookies,
    set: value => cookieWrites.push(value),
  });

  const storage = new Map(storedChoice ? [[choiceKey, storedChoice]] : []);
  const window = new EventTarget();
  const requestQueues = [];
  const headAppend = document.head.append.bind(document.head);
  document.head.append = (...children) => {
    requestQueues.push(Array.from(window.wizAnalyticsLayer ?? [], line => structuredClone(Array.from(line))));
    headAppend(...children);
  };
  window.doNotTrack = doNotTrack;
  window.localStorage = {
    getItem: key => {
      if (blockedStorage) throw new Error("storage blocked");
      return storage.get(key);
    },
    setItem: (key, value) => {
      if (blockedStorage || blockedWrites) throw new Error("storage blocked");
      storage.set(key, value);
    },
  };
  const navigator = { onLine: true, ...navigatorOptions };
  let time = 0;
  const context = createContext({
    window, document, navigator, location: new URL(href), URL,
    performance: { now: () => time },
  });
  const run = () => runInContext(source, context);
  run();
  const commands = () => Array.from(window.wizAnalyticsLayer ?? [], line => structuredClone(Array.from(line)));
  const options = kind => document.body.findClass(`wiz-analytics-${kind}`);
  const button = (parent, name) => parent.children
    .find(child => child.className === "wiz-analytics-choices")?.children
    .find(child => child.textContent === name);
  const click = (node, trusted = true) => node.emit("click", { isTrusted: trusted });
  const load = () => document.head.children[0]?.emit("load");
  const events = () => commands().filter(([type]) => type === "event");
  const link = href => {
    const node = document.createElement("a");
    node.setAttribute("href", href);
    return node;
  };
  function installButton(dataset) {
    const node = document.createElement("button");
    node.dataset = { wizInstallCopy: "", ...dataset };
    return node;
  }
  return {
    window, document, commands, events, options, button, click, load, storage, run, link, installButton,
    cookieWrites, navigator, requestQueues,
    requests: document.head.children,
    advance: milliseconds => { time += milliseconds; },
  };
}

function accept(env) {
  env.click(env.button(env.options("prompt"), "Accept"));
}

function decline(env) {
  env.click(env.button(env.options("prompt"), "Decline"));
}

function visiblePrompt(env) {
  return env.options("prompt")?.hidden === false;
}

test("the public product homepages and known DocWiz guides offer an equal opt-in", () => {
  const products = [
    "CoreWiz", "StartWiz", "SpaceWiz", "SearchWiz", "CopyWiz", "ZipWiz", "McpWiz",
    "DiskWiz", "ApiWiz", "GrepWiz", "HashWiz", "WatchWiz", "BenchWiz", "TaskWiz", "DocWiz", "ExeWiz",
  ];
  const routes = [
    ...["FileWiz", "KeyWiz", "ShellWiz", "StoreWiz", "SortWiz", "BootWiz", ...products].map(name => `/${name}/`),
    ...products.map(name => `/DocWiz/${name.toLowerCase()}/`),
  ];
  for (const route of routes) {
    const env = environment({ href: origin + route });
    const prompt = env.options("prompt");
    assert.ok(visiblePrompt(env), route);
    assert.equal(env.button(prompt, "Accept").className, env.button(prompt, "Decline").className);
    assert.equal(env.options("settings-button").textContent, "Privacy and analytics");
    assert.equal(env.options("policy").href, `${origin}/DocWiz/privacy/`);
    assert.equal(env.requests.length, 0);
    assert.equal(env.storage.size, 0);
    assert.equal(env.cookieWrites.length, 0);
  }
});

test("unconfigured, offline, private, non-HTTPS and out-of-scope pages stay dormant", () => {
  for (const setup of [
    { id: "" }, { id: "G-XXXXXXXXXX" }, { id: "GTM-TEST" }, { id: "G-<script>" },
    { href: "http://localhost:3000/StartWiz/" },
    { href: "file:///StartWiz/index.html" },
    { href: "http://batchrouter.github.io/StartWiz/" },
    { href: "https://batchrouter.github.io:444/StartWiz/" },
    { href: "https://batchrouter.github.io.example/StartWiz/" },
    { href: origin + "/other/" },
    { href: origin + "/other/index.html" },
    { href: origin + "/index.htm" },
    { href: origin + "/StartWiz-preview/" },
    { href: origin + "/ZipWiz/research/lab/combinations/unknown.html" },
    { href: origin + "/ZipWiz/research/lab/combinations/index.html" },
    { href: origin + "/ZipWiz/research/lab/combinations/scores.html/index.html" },
    { href: origin + "/CopyWiz/research.html/index.html" },
    { href: origin + "/DocWiz/privacy/" },
    { href: origin + "/DocWiz/privacy/index.html" },
    { href: origin + "/DocWiz/unknown/" },
    { href: origin + "/DocWiz/unknown/index.html" },
    { href: origin + "/docwiz/grepwiz/" },
    { navigatorOptions: { onLine: false } },
    { navigatorOptions: { doNotTrack: "1" } },
    { navigatorOptions: { msDoNotTrack: "yes" } },
    { navigatorOptions: { globalPrivacyControl: true } },
    { doNotTrack: "yes" },
  ]) {
    const env = environment({ storedChoice: `${measurementId}:accepted`, ...setup });
    assert.equal(env.options("prompt"), undefined, JSON.stringify(setup));
    assert.equal(env.options("settings-button"), undefined);
    assert.equal(env.requests.length, 0);
    assert.equal(env.commands().length, 0);
    assert.equal(env.cookieWrites.length, 0);
  }
});

test("the two landing URLs share the canonical Wiz catalog page view", () => {
  for (const path of ["/", "/index.html"]) {
    const env = environment({ href: origin + path + "?local=value#heading" });
    assert.ok(visiblePrompt(env));
    assert.equal(env.requests.length, 0);
    accept(env);
    env.load();
    assert.deepEqual(env.events(), [["event", "page_view", {
      page_location: origin + "/",
      page_title: "Wiz tools",
      page_referrer: "about:blank",
      ignore_referrer: true,
      send_to: measurementId,
      wiz_site: "wiz",
      wiz_page: "/",
      wiz_product: "wiz",
    }]]);
  }
});

test("sitemapped research pages mount consent and retain their exact canonical paths", () => {
  const expected = [
    ["/CopyWiz/research.html", "copywiz"],
    ["/ZipWiz/research/", "zipwiz"],
    ["/ZipWiz/research/release/", "zipwiz"],
    ["/ZipWiz/research/lab/combinations/benchmarks.html", "zipwiz"],
    ["/ZipWiz/research/lab/combinations/combinations.html", "zipwiz"],
    ["/ZipWiz/research/lab/combinations/scores.html", "zipwiz"],
    ["/ZipWiz/research/lab/combinations/software.html", "zipwiz"],
    ["/ZipWiz/research/lab/combinations/top5.html", "zipwiz"],
  ];
  for (const [path, product] of expected) {
    const env = environment({ href: origin + path + "?local=value#heading" });
    assert.ok(visiblePrompt(env), path);
    assert.equal(env.requests.length, 0);
    accept(env);
    env.load();
    const [[, event, fields]] = env.events();
    assert.equal(event, "page_view");
    assert.equal(fields.wiz_site, product);
    assert.equal(fields.wiz_product, product);
    assert.equal(fields.wiz_page, path);
    assert.equal(fields.page_location, origin + path);
  }
});

test("index.html aliases work only on existing directory routes and report the slash path", () => {
  for (const path of [
    "/StartWiz/", "/CopyWiz/", "/ZipWiz/research/", "/ZipWiz/research/release/",
    "/DocWiz/", "/DocWiz/zipwiz/", "/DocWiz/docwiz/",
  ]) {
    const env = environment({ href: origin + path + "index.html?local=value#heading" });
    assert.ok(visiblePrompt(env), path);
    accept(env);
    env.load();
    const [[, event, fields]] = env.events();
    assert.equal(event, "page_view");
    assert.equal(fields.wiz_page, path);
    assert.equal(fields.page_location, origin + path);
  }
});

test("untrusted clicks and decline do not load Google or simulate consent", () => {
  const env = environment();
  env.click(env.button(env.options("prompt"), "Accept"), false);
  assert.ok(visiblePrompt(env));
  assert.equal(env.storage.size, 0);
  decline(env);
  assert.equal(env.storage.get(choiceKey), `${measurementId}:declined`);
  assert.equal(visiblePrompt(env), false);
  assert.equal(env.requests.length, 0);
  assert.equal(env.cookieWrites.length, 0);
  assert.equal(env.window[disableFlag], true);
});

test("explicit acceptance loads a single tag and sends one sanitized manual page view", () => {
  const env = environment({ href: `${origin}/DocWiz/grepwiz/?utm_source=private#user-data` });
  const manualDownload = env.link("https://github.com/BatchRouter/GrepWiz/releases/download/v0.1.0/grepwiz-linux-x64.tar.gz");
  env.document.emit("click", { target: manualDownload, isTrusted: true });
  accept(env);
  assert.equal(env.storage.get(choiceKey), `${measurementId}:accepted`);
  assert.equal(env.requests.length, 1);
  assert.equal(env.events().length, 0);
  const request = env.requests[0];
  assert.equal(request.src, `https://www.googletagmanager.com/gtag/js?id=${measurementId}&l=wizAnalyticsLayer`);
  assert.equal(request.referrerPolicy, "no-referrer");
  assert.equal(env.window[disableFlag], true);
  const [beforeRequest] = env.requestQueues;
  assert.deepEqual(beforeRequest.map(([command]) => command), ["consent", "set", "set", "set"]);
  const defaults = beforeRequest.at(-1)[1];
  assert.equal(defaults.send_page_view, false);
  assert.equal(defaults.page_location, `${origin}/DocWiz/grepwiz/`);
  assert.equal(defaults.page_referrer, "about:blank");
  assert.equal(defaults.cookie_prefix, "wiz");
  assert.equal(defaults.cookie_domain, "none");
  env.load();
  assert.equal(env.window[disableFlag], false);
  const config = env.commands().find(([type]) => type === "config")[2];
  assert.equal(config.send_page_view, false);
  assert.equal(config.allow_google_signals, false);
  assert.equal(config.allow_ad_personalization_signals, false);
  assert.equal(config.cookie_prefix, "wiz");
  assert.equal(config.cookie_domain, "none");
  assert.equal(config.cookie_update, false);
  assert.equal(config.cookie_expires, 90 * 86400);
  const consent = env.commands().find(([type]) => type === "consent")[2];
  assert.deepEqual(consent, {
    analytics_storage: "denied", ad_storage: "denied", ad_user_data: "denied", ad_personalization: "denied",
  });
  assert.deepEqual(
    env.commands().find(([type, mode]) => type === "consent" && mode === "update"),
    ["consent", "update", { analytics_storage: "granted" }],
  );
  assert.deepEqual(env.events(), [["event", "page_view", {
    page_location: `${origin}/DocWiz/grepwiz/`,
    page_title: "DocWiz · GrepWiz",
    page_referrer: "about:blank",
    ignore_referrer: true,
    send_to: measurementId,
    wiz_site: "docwiz",
    wiz_page: "/DocWiz/grepwiz/",
    wiz_product: "grepwiz",
  }]]);
  assert.doesNotMatch(JSON.stringify(env.commands()), /private|user-data|outside\.example|secret/);
  env.run();
  env.window.emit("pageshow");
  assert.equal(env.requests.length, 1);
  assert.equal(env.events().length, 1);
});

test("withdrawal clears only Wiz cookies and blocks subsequent sends without a Google ping", () => {
  const env = environment({
    cookies: "unrelated=value; _ga=old; wiz_ga=analytics; wiz_ga_FAKE123456=analytics",
    storedChoice: `${measurementId}:accepted`,
  });
  env.load();
  const before = env.commands().length;
  const settings = env.options("settings-button");
  env.click(settings);
  assert.equal(env.options("dialog").open, true);
  assert.equal(env.document.activeElement.id, "wiz-analytics-settings-title");
  env.click(env.button(env.options("dialog"), "Decline"));
  assert.equal(env.options("dialog").open, false);
  assert.equal(env.document.activeElement, settings);
  assert.equal(env.window[disableFlag], true);
  assert.deepEqual(env.cookieWrites.map(cookie => cookie.split("=", 1)[0]), ["wiz_ga", "wiz_ga_FAKE123456"]);
  const target = env.link("https://github.com/BatchRouter/ApiWiz/releases/download/v0.1.0/apiwiz.exe");
  env.document.emit("click", { target, isTrusted: true });
  assert.equal(env.commands().length, before);
  assert.equal(env.requests.length, 1);
  const revisit = environment({ storedChoice: env.storage.get(choiceKey) });
  assert.equal(revisit.requests.length, 0);
  assert.equal(visiblePrompt(revisit), false);
});

test("a cross-tab change before script load drops queued actions and keeps the tag disabled", () => {
  const env = environment({ storedChoice: `${measurementId}:accepted` });
  const target = env.link("https://github.com/BatchRouter/DiskWiz/releases/download/v0.1.0/diskwiz.zip");
  const [beforeRequest] = env.requestQueues;
  env.document.emit("click", { target, isTrusted: true });
  env.window.emit("storage", { key: choiceKey, newValue: `${measurementId}:declined` });
  env.load();
  assert.equal(env.window[disableFlag], true);
  assert.deepEqual(env.commands(), beforeRequest);
  assert.equal(env.requests.length, 1);
});

test("records allowed release downloads and successful marked install copies only", () => {
  const env = environment({ href: `${origin}/DocWiz/zipwiz/` });
  accept(env);
  env.load();
  const realLink = env.link(
    "https://github.com/BatchRouter/SpaceWiz/releases/download/v0.6.0/spacewiz_x64_windows.zip?token=private#fragment",
  );
  const nested = env.document.createElement("span");
  realLink.append(nested);
  env.document.emit("click", { target: nested, isTrusted: true });
  env.document.emit("click", { target: nested, isTrusted: true });
  const blockedLinks = [
    "https://github.com/BatchRouter/SpaceWiz/releases/tag/v0.6.0",
    "https://github.com/BatchRouter/SpaceWiz/releases/download/v0.6.0/SHA256SUMS",
    "https://github.com/BatchRouter/SpaceWiz/releases/download/v0.6.0/asset.zip/more",
    "https://github.com/BatchRouter/PrivateWiz/releases/download/v0.6.0/file.zip",
    "https://github.com/SomeoneElse/SpaceWiz/releases/download/v0.6.0/file.zip",
    "https://other.example/BatchRouter/SpaceWiz/releases/download/v0.6.0/file.zip",
  ];
  for (const url of blockedLinks) {
    env.document.emit("click", { target: env.link(url), isTrusted: true });
  }
  env.advance(1000);
  env.document.emit("click", { target: realLink, isTrusted: false });

  const valid = env.installButton({ wizProduct: "zipwiz", wizOs: "macos", wizMethod: "script" });
  const invalid = env.installButton({ wizProduct: "zipwiz", wizOs: "macos", wizMethod: "private command" });
  env.document.emit("click", { target: valid, isTrusted: true });
  env.document.emit("wiz:install-copy", { target: invalid, detail: "private command" });
  env.document.emit("wiz:install-copy", { target: valid, detail: "private command" });
  env.document.emit("wiz:install-copy", { target: valid });

  assert.deepEqual(env.events().map(([, name]) => name), ["page_view", "download_click", "install_copy"]);
  const [, [, , download], [, , copy]] = env.events();
  assert.equal(download.wiz_product, "spacewiz");
  assert.equal(download.wiz_platform, "windows");
  assert.equal(download.wiz_format, "zip");
  assert.equal(copy.wiz_product, "zipwiz");
  assert.equal(copy.wiz_platform, "macos");
  assert.equal(copy.wiz_method, "script");
  assert.doesNotMatch(JSON.stringify(env.events()), /token=|private|fragment|github\.com\//);
});

test("offline and browser privacy changes suspend collection without another page view", () => {
  const env = environment({ storedChoice: `${measurementId}:accepted` });
  env.load();
  assert.equal(env.events().length, 1);
  env.navigator.onLine = false;
  env.window.emit("offline");
  assert.equal(env.window[disableFlag], true);
  assert.equal(env.options("settings-button").hidden, true);
  env.navigator.onLine = true;
  env.window.emit("online");
  assert.equal(env.window[disableFlag], false);
  assert.equal(env.requests.length, 1);
  assert.equal(env.events().length, 1);
  env.navigator.globalPrivacyControl = true;
  env.window.emit("pageshow");
  assert.equal(env.window[disableFlag], true);
  assert.equal(visiblePrompt(env), false);
});

test("consent remains page-local when storage is denied, and a new ID prompts again", () => {
  const env = environment({ blockedStorage: true });
  accept(env);
  env.load();
  env.window.emit("pageshow");
  assert.equal(env.events().length, 1);
  assert.equal(visiblePrompt(env), false);
  assert.equal(env.storage.size, 0);
  const newer = environment({ storedChoice: "G-OLD1234567:accepted" });
  assert.ok(visiblePrompt(newer));
  assert.equal(newer.requests.length, 0);
});

test("a failed storage write cannot restore consent after this page revokes it", () => {
  const env = environment({ storedChoice: `${measurementId}:accepted`, blockedWrites: true });
  env.load();
  env.click(env.options("settings-button"));
  env.click(env.button(env.options("dialog"), "Decline"));
  assert.equal(env.storage.get(choiceKey), `${measurementId}:accepted`);
  env.window.emit("pageshow");
  assert.equal(env.window[disableFlag], true);
  assert.equal(env.events().length, 1);
});
