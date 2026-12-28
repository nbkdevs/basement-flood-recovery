"use strict";
const test = require("node:test");
const assert = require("node:assert/strict");
const { estimateRecovery, formatMarkdown } = require("../lib/recovery");
test("calculates recovery and formats markdown", () => {
  const r = estimateRecovery({ areaSqFt: 700, depthInches: 4, finish: "finished", sewage: true });
  assert.ok(r.waterGallons > 1700);
  assert.match(formatMarkdown(r), /Standing Water/);
});
