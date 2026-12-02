import { test } from "node:test";
import assert from "node:assert/strict";
import { mergeProgress, newestConfig } from "../src/lib/sync.ts";

const job = (sequence, stage = "downloading", extra = {}) => ({ job_id: "one", package_id: "jdk", sequence, stage, bytes: sequence * 100, total: 1000, speed: 100, error: null, ...extra });

test("an old snapshot cannot roll back live download progress", () => {
  const state = mergeProgress({}, job(8));
  assert.equal(mergeProgress(state, job(3)), state);
  assert.equal(mergeProgress(state, job(9)).one.bytes, 900);
});
test("invoke responses and stale events cannot reopen a terminal download", () => {
  for (const stage of ["completed", "failed", "cancelled"]) {
    const state = mergeProgress({}, job(10, stage));
    assert.equal(mergeProgress(state, job(0, "metadata")), state);
    assert.equal(mergeProgress(state, job(11)), state);
  }
});
test("retry is a separate job and history never evicts a running job", () => {
  let state = mergeProgress({}, job(1));
  for (let index = 0; index < 60; index++) state = mergeProgress(state, job(2, "failed", { job_id: `finished-${index}` }));
  assert.equal(Object.keys(state).length, 51);
  assert.equal(state.one.stage, "downloading");
  assert.equal(state["finished-0"], undefined);
  state = mergeProgress(state, job(0, "metadata", { job_id: "retry" }));
  assert.equal(state.retry.stage, "metadata");
});
test("an old tray or request result cannot replace a newer config", () => {
  const current = { revision: 4, theme: "dark", global_jdk_id: "jdk21" };
  assert.equal(newestConfig(current, { revision: 3 }), current);
  assert.deepEqual(newestConfig(current, { revision: 5 }), { revision: 5 });
  assert.equal(newestConfig(null, current), current);
});
