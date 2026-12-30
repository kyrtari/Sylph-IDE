import assert from "node:assert/strict";
import { inspectLines, resourceHistory } from "../src/services/insights.ts";

const config = inspectLines("# heading\r\nCONFIG_ONE=y\r\n# CONFIG_TWO is not set\r\n", true);
assert.deepEqual(config.map(row => row.line), [2,3]);
const tree = inspectLines("aliases {\n led0 = &user_led; /* generated */\n};\nmodel = \"board\";", false);
assert.deepEqual(tree[1], {line:2, parent:"aliases", text:"led0 = &user_led;"});
assert.equal(tree[2].parent,"");

const history = resourceHistory();
const image = (sha256, flash_bytes, ram_bytes) => ({elf:{sha256},flash_bytes,ram_bytes});
const ctx = {config:{name:"Debug"}};
assert.equal(history.compare(ctx,image("a",100,20)),undefined);
assert.equal(history.compare({config:{name:"Release"}},image("b",112,18)),undefined);
assert.equal(history.compare(ctx,image("invalid",null,null)),undefined);
for(let i=0;i<2;i++)assert.deepEqual(history.compare(ctx,image("b",112,18)),{flash:12,ram:-2});
history.clear();
assert.equal(history.compare(ctx,image("c",128,32)),undefined);
console.log("PASS Kconfig, DTS aliases, per-config ELF deltas and reset");
