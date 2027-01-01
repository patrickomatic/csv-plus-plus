import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
import { compile_csv, compile_preview, compile_xlsx } from "./src/playground/csvpp.js";

// Node does not fetch file: URLs. Serve just the generated binary from disk.
let loads = 0;
globalThis.fetch = async url => {
    assert.equal(url.href, new URL("./src/playground/pkg/csvpp_bg.wasm", import.meta.url).href);
    loads++;
    return new Response(await readFile(url), { headers: { "Content-Type": "application/wasm" } });
};
const source = "use rates\n---\nTea|=price";
const options = { delimiter: "|", files: { "rates.csvpp": "price := 5\n---" } };
const [csv, xlsx] = await Promise.all([compile_csv(source, options), compile_xlsx(source, options)]);
assert.equal(loads, 1);
assert.equal(csv, "Tea,=5\n");
assert.deepEqual([...xlsx.slice(0, 4)], [80, 75, 3, 4]);
assert.deepEqual((await compile_preview('"Tea, hot",2')).rows, [["Tea, hot", "2"]]);
await assert.rejects(compile_csv('"open'), /Unterminated quoted field/);
await assert.rejects(compile_csv(source), /rates/);
assert.equal(await compile_csv("price := 5\n---\nTea,[[var=q]]2,=q*price"), "Tea,2,=(B1 * 5)\n");
