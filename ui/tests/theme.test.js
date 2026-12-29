"use strict";
const {test} = require("node:test");
const assert = require("node:assert/strict");
const form = require("./form");

test("theme selection applies one palette and sends the saved theme name", () => {
  const {field, classes, messages} = form();
  for (const theme of ["Silver", "Dark", "Blue"]) {
    field("theme").onchange({target: {value: theme}});
    assert.equal(field("theme").value, theme);
    assert.deepEqual([...classes], theme === "Blue" ? [] : [theme.toLowerCase()]);
    assert.deepEqual(messages.at(-1), {action: "Theme", data: theme});
  }
});
