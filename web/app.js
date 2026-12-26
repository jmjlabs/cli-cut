import init, { run_cut } from "./pkg/cli_cut.js";

const statusEl = document.getElementById("wasmStatus");
const terminalEl = document.getElementById("terminalOut");
const cmdBadge = document.getElementById("cmdBadge");
const fieldsEl = document.getElementById("fieldsInput");
const delimEl = document.getElementById("delimInput");
const flagS = document.getElementById("flagS");
const inputEl = document.getElementById("inputText");
let ready = false;

const PRESETS = {
  csv: {
    d: ",", f: "1,3", s: false,
    text: "id,name,role,team\n1,alice,arch,core\n2,bob,eng,infra\n# no comma here\n",
  },
  tsv: {
    d: "\\t", f: "2-", s: true,
    text: "100\talpha\tactive\n101\tbeta\tpaused\nheader-without-tab\n",
  },
  passwd: {
    d: ":", f: "1,7", s: true,
    text: "root:x:0:0:root:/root:/bin/bash\nnobody:x:65534:65534:nobody:/:/sbin/nologin\n",
  },
};

function run() {
  if (!ready) return;
  const res = JSON.parse(run_cut(inputEl.value, fieldsEl.value, delimEl.value, flagS.checked));
  cmdBadge.textContent = `cli-cut -d '${delimEl.value}' -f ${fieldsEl.value}${flagS.checked ? " -s" : ""}`;
  if (!res.ok) {
    terminalEl.textContent = `cli-cut: ${res.error}`;
    return;
  }
  terminalEl.textContent = res.output;
}

for (const btn of document.querySelectorAll("[data-preset]")) {
  btn.addEventListener("click", () => {
    const p = PRESETS[btn.dataset.preset];
    if (!p) return;
    delimEl.value = p.d;
    fieldsEl.value = p.f;
    flagS.checked = p.s;
    inputEl.value = p.text;
    run();
  });
}
for (const el of [fieldsEl, delimEl, inputEl]) el.addEventListener("input", run);
flagS.addEventListener("change", run);
document.getElementById("runBtn").addEventListener("click", run);

init().then(() => {
  ready = true;
  statusEl.textContent = "Rust WASM Ready";
  statusEl.classList.add("ready");
  run();
}).catch((err) => {
  statusEl.textContent = "WASM Load Error";
  terminalEl.textContent = String(err);
});
