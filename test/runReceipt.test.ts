import { resolve } from "node:path";
import { expect, it } from "vitest";
import { EXECUTION_FILE, executionFilePath, parseExecutionReceipt, terminalExecution, type ExecutionReceipt } from "../npm/lib/runReceipt.js";

const directory = resolve("run");
const receipt: ExecutionReceipt = {
  version: 1, requestId: "r1", ownerId: "o1", state: "succeeded", runDirectory: directory,
  meshPath: resolve("run/case.mdpa"), createdAt: 1, updatedAt: 2, artifacts: [],
};

it("reads back a receipt written for the same directory", () => {
  expect(parseExecutionReceipt(JSON.stringify(receipt), directory)).toEqual(receipt);
  expect(executionFilePath("run")).toBe(resolve("run", EXECUTION_FILE));
});

it("follows a run directory that moved, and leaves files outside it alone", () => {
  const artifacts = [{ role: "result", path: resolve("run/out/a.vtk") }, { role: "source", path: resolve("shared.step") }];
  const moved = parseExecutionReceipt(JSON.stringify({ ...receipt, artifacts }), resolve("moved"));
  expect(moved?.meshPath).toBe(resolve("moved/case.mdpa"));
  expect(moved?.artifacts.map((a) => a.path)).toEqual([resolve("moved/out/a.vtk"), resolve("shared.step")]);
});

it("rejects damaged or incomplete text", () => {
  expect(parseExecutionReceipt("{", directory)).toBeUndefined();
  expect(parseExecutionReceipt(JSON.stringify({ ...receipt, state: "unknown" }), directory)).toBeUndefined();
});

it("knows which states are final", () => {
  const states = ["dispatching", "running", "uncertain", "succeeded", "failed", "cancelled"] as const;
  expect(states.filter((state) => terminalExecution({ ...receipt, state }))).toEqual(["succeeded", "failed", "cancelled"]);
});
