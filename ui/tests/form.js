"use strict";

const {readFileSync} = require("node:fs");
const {Script} = require("node:vm");
const app = new Script(readFileSync(require.resolve("../app.js"), "utf8"), {filename: "app.js"});

// Give each test its own form and IPC stub while running the actual WebView script.
function form() {
  const fields = new Map();
  function element() {
    return {
      value: "", children: [], classList: {toggle() {}},
      add() {}, setAttribute() {},
      append(child) {
        child.parentElement = this;
        this.children.push(child);
        if (child.id) fields.set(child.id, child);
      },
      querySelectorAll() { return this.children; }
    };
  }
  function field(id) {
    if (!fields.has(id)) fields.set(id, element());
    return fields.get(id);
  }
  const context = {
    window: {ipc: {postMessage() {}}},
    Option: class {},
    document: {
      createElement: element, getElementById: field, querySelector: field,
      querySelectorAll: selector => selector.includes("numeric") ? [field("count")] : [],
      addEventListener() {}
    }
  };
  app.runInNewContext(context);
  for (const key of ["length", "numbers", "specials", "uppercase", "lowercase", "words"]) {
    field(key + "Minimum").value = "1";
    field(key + "Maximum").value = "2";
  }
  field("count").value = "1";
  field("symbols").value = "!";
  field("candidate").value = "sample";
  return {field, ...context};
}

module.exports = form;
