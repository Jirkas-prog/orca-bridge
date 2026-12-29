// Headless test for the inline settings panel hosted by Orca's Plugins dialog.
const fs = require("node:fs");
const vm = require("node:vm");
const assert = require("node:assert/strict");
const file = fs.readFileSync("src/plugin/orca_bridge_plugin_any.py","utf8");
const html = file.split('return """')[1].split('"""')[0];
const script = html.match(/<script>([\s\S]+?)<\/script>/)[1];
const controls = new Map(Array.from(html.matchAll(/id="(\w+)"/g),m=>[m[1],{}]));
const el = id => controls.get(id);
let config = {otherSetting:7}, callback, readOnly=false;
const orca = {
    getContext:()=>({scope:"global",readOnly}),
    getConfig:()=>config,
    onConfig:fn=>{callback=fn;fn(config)},
    saveConfig:next=>{config=next;callback(next)},
    restoreDefaults:()=>orca.saveConfig({}),
};
const options=[];
el("slots").add=option=>options.push(option);
function Option(text,value){this.text=text;this.value=value}
vm.runInNewContext(script,{document:{getElementById:el},window:{orca},Option});
assert.equal(options.length,17);
assert.equal(el('slots').value,'');
el('slots').value='4';
el('slots').onchange();
assert.ok(el('layout').textContent.includes('A4') && el('layout').textContent.includes('Ext'));
assert.ok(!el('layout').textContent.includes('B1'));
assert.equal(el('lang').value,'Cs');
assert.equal(el('manual').checked,false);
assert.ok(el('mode').textContent.includes("Pouze import"));
el('lang').value="En";
el('manual').checked=true;
el('manual').onchange();
el('save').onclick();
assert.equal(config.language,"En");
assert.equal(config.virtual_slots,4);
el('slots').value='16';
el('save').onclick();
assert.ok(el('layout').textContent.includes('D4'));
el('slots').value='0';
el('save').onclick();
assert.equal(config.virtual_slots,0);
assert.ok(!el('layout').textContent.includes('A1'));
el('slots').value='';
el('save').onclick();
assert.ok(!Object.hasOwn(config,'virtual_slots'));
assert.equal(config.import_only,true);
assert.equal(config.otherSetting,7);
assert.ok(el('note').textContent.includes("manually"));
el('reset').onclick();
assert.equal(el('manual').checked,false);
readOnly=true;
callback(config);
assert.ok(el('save').disabled && el('reset').disabled && el('manual').disabled);
assert.ok(el('slots').disabled);
console.log("OrcaBridge config panel | CS / EN, mode, save, reset, read-only OK");
