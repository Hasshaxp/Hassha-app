import { test } from "node:test";
import assert from "node:assert/strict";
import { ago, mc, pct, short, spark, tokens, usd } from "../dist/index.js";

test("dollars", () => {
  assert.equal(usd(null), "—");
  assert.equal(usd(1.4), "$1.4");
  assert.equal(usd(953.2), "$953");
  assert.equal(usd(14545.1), "$14.5K");
  assert.equal(usd(892672089.8), "$892.7M");
  assert.equal(usd(5.36e9), "$5.36B");
});

test("market caps keep four figures", () => {
  assert.equal(mc(1.4016), "$1.40");
  assert.equal(mc(1553.58), "$1.554K");
  assert.equal(mc(45133), "$45.13K");
  assert.equal(mc(451300), "$451.3K");
  assert.equal(mc(1204000), "$1.204M");
});

test("percent, tokens, addresses, ages and sparks", () => {
  assert.equal(pct(3.4199), "+3.4%");
  assert.equal(pct(-12), "-12.0%");
  assert.equal(pct(224.4), "+224%");
  assert.equal(pct(91.4, false), "91.4%");
  assert.equal(tokens(34199203.154141), "34.20M");
  assert.equal(short("2chu7TJy2if1R234kBUdXgwA5YYN1ku56QYzQG2Qpump", 5), "2chu7…Qpump");
  assert.equal(ago(1_000, 61_000), "1m");
  assert.equal(ago(0), "—");
  assert.equal(spark([1, 2, 3]), "▁▅█");
  assert.equal(spark([5]), "");
});
