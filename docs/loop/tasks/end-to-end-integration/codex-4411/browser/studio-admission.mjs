// Run on Wick with the two public Pages files in DIR. Only localhost serves the probe.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { join } from "node:path";

const [dir] = process.argv.slice(2);
const files = {};
for (const [name, blob] of Object.entries({
  "models.json": "3803bf221d9fdb1ebc012f92e3b160baa203f7af",
  "uor-r4-runtime.mjs": "fbfa5a8212c5e24f3eaf0aca34916e8fdfbc5e6c",
})) {
  const bytes = await readFile(join(dir, name));
  const id = createHash("sha1").update("blob " + bytes.length + "\0").update(bytes).digest("hex");
  assert.equal(id, blob, name);
  files[name] = bytes;
}
const id = "butterfly-v4-4411";
const catalog = JSON.parse(files["models.json"]);
const alternate = { ...catalog, models: [...catalog.models, {id, kind:"native-checkpoint", format:"UORBFY04"}] };
const page = `<!doctype html><script type="module">
  import { getCatalog, ensureModelLoaded } from "./uor-r4-runtime.mjs";
  try {
    const view = await getCatalog();
    let error = null;
    try { await ensureModelLoaded("uor-r4:${id}", {allowOffOriginHydration:false}); }
    catch (e) { error = e.message; }
    await fetch("./result", {method:"POST",body:JSON.stringify({
      catalog:view.models.map(m=>[m.id,m.format]), engine:view.status.engine, error,
    })});
  } catch(e) { await fetch("./result",{method:"POST",body:JSON.stringify({failed:e.message})}); }
</script>`;

for (const [mode, input] of [["published",files["models.json"]],["added-entry",Buffer.from(JSON.stringify(alternate))]]) {
  let accept;
  const result = new Promise(resolve=>{accept=resolve;});
  const paths = [];
  const server = createServer(async (req,res)=>{
    paths.push(req.url);
    if (req.url==="/result" && req.method==="POST") {
      const chunks=[];
      for await (const chunk of req) chunks.push(chunk);
      res.end();
      accept(JSON.parse(Buffer.concat(chunks)));
      return;
    }
    const asset = {
      "/":["text/html",page],"/models.json":["application/json",input],
      "/uor-r4-runtime.mjs":["text/javascript",files["uor-r4-runtime.mjs"]],
    }[req.url];
    if (!asset) { res.writeHead(404); res.end(); return; }
    res.writeHead(200,{"Content-Type":asset[0],
      "Content-Security-Policy":"default-src 'self'; script-src 'self' 'unsafe-inline'; connect-src 'self'"}); res.end(asset[1]);
  });
  await new Promise(resolve=>server.listen(0,"127.0.0.1",resolve));
  const browser = spawn("google-chrome",["--headless=new","--disable-gpu","--disable-background-networking",
    "--no-first-run","--disable-dev-shm-usage","--user-data-dir="+join(dir,"profile-"+mode),
    "http://127.0.0.1:"+server.address().port+"/"],{stdio:"ignore"});
  const exited = new Promise(resolve=>browser.once("exit",resolve));
  let timer;
  try {
    const observed = await Promise.race([result,exited.then(()=>{throw Error("Chrome exited before result");}),
      new Promise((_,reject)=>{timer=setTimeout(()=>reject(Error("Studio admission timed out")),30000);})]);
    assert.deepEqual(observed.catalog,[["qwen3-0.6b","UORR4V13"],["qwen3-1.7b","UORR4V13"]]);
    assert.equal(observed.error,"Unknown UOR-R4 model id: "+id);
    assert.ok(paths.includes("/models.json"));
    assert.ok(paths.every(p=>["/","/models.json","/uor-r4-runtime.mjs","/result","/favicon.ico"].includes(p)));
    await writeFile(join(dir,mode+".json"),JSON.stringify({mode,...observed,paths},null,2)+"\n",{flag:"wx"});
  } finally {
    clearTimeout(timer); browser.kill(); await exited; server.close();
  }
}
