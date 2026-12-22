"use strict";

const assert = require("node:assert/strict");
const {test} = require("node:test");
const form = require("./form");

// Checks required, malformed and out-of-range edits for each numeric input.
test("Should_Identify_Invalid_Numeric_Fields", () => {
  // Arrange
  const {field, validationErrors} = form();
  const ranges = {length: "Length", numbers: "Numbers", specials: "Special Characters",
    uppercase: "Uppercase Letters", lowercase: "Lowercase Letters", words: "Words"};
  const inputs = [["count", "Passwords to generate", 1, 10000]];
  for (const [key, label] of Object.entries(ranges)) {
    for (const side of ["Minimum", "Maximum"]) {
      inputs.push([key + side, side + " " + label, ["length", "words"].includes(key) ? 1 : 0, 1024]);
    }
  }
  for (const [id, label, min, max] of inputs) {
    const original = field(id).value;
    for (const value of ["", "1a", "1.5", String(min - 1), String(max + 1)]) {
      field(id).value = value;

      // Act
      const errors = validationErrors(false);

      // Assert
      assert.deepEqual(structuredClone(errors), [{ids: [id], message: value
        ? `${label} must be between ${min} and ${max}.` : label + " is required."}]);
    }
    field(id).value = original;
  }
});

// Confirms that reversed ranges identify both endpoints and equal limits are valid.
test("Should_Mark_Both_Endpoints_Only_When_A_Range_Is_Reversed", () => {
  for (const key of ["length", "numbers", "specials", "uppercase", "lowercase", "words"]) {
    // Arrange
    const {field, validationErrors} = form();
    const ids = [key + "Minimum", key + "Maximum"];
    field(ids[0]).value = "1024";
    field("count").value = "10000";

    // Act
    const reversed = validationErrors(false);
    field(ids[1]).value = "1024";
    const equal = validationErrors(false);

    // Assert
    assert.equal(reversed.length, 1);
    assert.deepEqual([...reversed[0].ids], ids);
    assert.match(reversed[0].message, /less than or equal/);
    assert.equal(equal.length, 0);
  }
});

// Verifies required symbols, optional empty lists and disallowed Unicode input.
test("Should_Allow_Only_Optional_Empty_Lists_Or_Valid_Symbols", () => {
  // Arrange
  const {field, validationErrors} = form();
  for (const [min, symbols, valid] of [
    ["0", "", true], ["1", "", false], ["1", "!£—", true],
    ["0", "A", false], ["1", "!", true], ["1", "4", false],
    ["1", " ", false], ["1", "😀", false], ["1", "\uD800", false]
  ]) {
    field("specialsMinimum").value = min;
    field("symbols").value = symbols;

    // Act
    const errors = validationErrors(false);

    // Assert
    assert.deepEqual(structuredClone(errors.flatMap(error => error.ids)), valid ? [] : ["symbols"]);
  }
});

// Requires a nonblank candidate for checking while allowing generation without one.
test("Should_Require_A_Candidate_Only_When_Checking", () => {
  // Arrange
  const {field, validationErrors} = form();
  field("candidate").value = " \t";

  // Act
  const check = validationErrors(true);
  const generate = validationErrors(false);
  field("candidate").value = "sample";
  const populated = validationErrors(true);

  // Assert
  assert.deepEqual(structuredClone(check), [{ids: ["candidate"], message: "Check a password is required."}]);
  assert.equal(generate.length, 0);
  assert.equal(populated.length, 0);
});
