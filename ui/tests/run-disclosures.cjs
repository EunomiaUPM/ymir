// After building Ymir, run from ui/ or a consumer with esbuild and jsdom available.
// Example: npm install --no-save --package-lock=false jsdom@26 esbuild && node tests/run-disclosures.cjs
const { JSDOM } = require("jsdom");
const { window: w } = new JSDOM('<div id="root"></div>', {
  pretendToBeVisual: true,
  url: "http://localhost/",
});
for (const k of [
  "window",
  "document",
  "HTMLElement",
  "Node",
  "Element",
  "Event",
  "CustomEvent",
  "getComputedStyle",
  "requestAnimationFrame",
  "cancelAnimationFrame",
  "MutationObserver",
  "localStorage",
])
  global[k] = w[k];
global.IS_REACT_ACT_ENVIRONMENT = true;
const src = require("node:fs").readFileSync(__dirname + "/disclosures.tsx", "utf8");
const local = process.cwd() === require("node:path").dirname(__dirname);
const output = require(process.cwd() + "/node_modules/esbuild").buildSync({
  write: false,
  alias: local ? {
    "@eunomia/ui/json": __dirname + "/components.ts",
    "@eunomia/ui": __dirname + "/components.ts",
  } : {},
  external: ["monaco-editor/*"],
  loader: { ".css": "empty" },
  stdin: { contents: src, loader: "tsx", resolveDir: process.cwd() },
  platform: "node",
  bundle: true,
  jsx: "automatic",
  outfile: "disclosures.cjs",
  format: "cjs",
  define: {
    "import.meta.env.PROD": "false",
    "import.meta.env.DEV": "true",
    "process.env.NODE_ENV": '"development"',
  },
});
new Function("require", output.outputFiles[0].text)(require);
