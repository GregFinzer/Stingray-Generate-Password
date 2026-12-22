"use strict";

const assert = require("node:assert/strict");
const {test} = require("node:test");
const form = require("./form");

// Checks that disabled word counts cannot prevent generation or persist invalid ranges.
test("Should_Ignore_Invalid_Word_Counts_For_Unreadable_Passwords", () => {
  // Arrange
  const {field, validationErrors, updateWords, readOptions} = form();
  field("style").value = "Unreadable";
  field("wordsMinimum").value = "";

  // Act
  updateWords();
  const errors = validationErrors(false);
  const options = readOptions();
  field("style").value = "AllWords";
  updateWords();
  const enabled = validationErrors(false);

  // Assert
  assert.equal(errors.length, 0);
  assert.deepEqual([...options.words], [2, 3]);
  assert.deepEqual([...enabled[0].ids], ["wordsMinimum"]);
});

// Verifies prevention of nonnumeric edits and cleanup of pasted text with caret preservation.
test("Should_Filter_Nonnumeric_Input_And_Preserve_The_Caret", () => {
  // Arrange
  const {field} = form();
  const input = field("count");
  let prevented = 0;
  const preventDefault = () => prevented++;
  input.value = "1x2a3";
  input.selectionStart = 4;
  let selection;
  input.setSelectionRange = (...args) => selection = args;

  // Act
  input.onbeforeinput({data: "123", preventDefault});
  input.onbeforeinput({data: "x", preventDefault});
  input.oninput();

  // Assert
  assert.equal(prevented, 1);
  assert.equal(input.value, "123");
  assert.deepEqual(selection, [2, 2]);
});

// Ensures empty or excessive counts cannot be stored as valid numbers during editing.
test("Should_Return_An_Invalid_Count_For_Incomplete_Edits", () => {
  // Arrange
  const {field, readOptions} = form();
  const edits = ["", "x", "10001", "999999", "0", "10000"];

  // Act
  const counts = edits.map(value => {
    field("count").value = value;
    return readOptions().count;
  });

  // Assert
  assert.deepEqual(counts, [10001, 10001, 10001, 10001, 0, 10000]);
});
