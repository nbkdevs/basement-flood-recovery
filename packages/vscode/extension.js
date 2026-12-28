"use strict";
const vscode = require("vscode");
const { estimateRecovery, formatMarkdown } = require("./lib/recovery");

function html() {
  return `<!doctype html><html><head><meta charset="utf-8"><style>
body{font-family:var(--vscode-font-family,system-ui);color:var(--vscode-foreground);background:var(--vscode-editor-background);padding:16px;max-width:640px}
.g{display:grid;grid-template-columns:1fr 1fr;gap:10px}label{display:block;font-size:12px;font-weight:600;margin:8px 0 4px}
input[type=number],select{width:100%;padding:6px 8px;background:var(--vscode-input-background);color:var(--vscode-input-foreground);border:1px solid var(--vscode-input-border,#555);border-radius:4px;box-sizing:border-box}
.card{margin-top:14px;padding:14px;border:1px solid var(--vscode-panel-border,#444);border-radius:8px}
table{width:100%;border-collapse:collapse;font-size:13px}td{padding:6px 0;border-bottom:1px solid var(--vscode-panel-border,#333)}td:last-child{text-align:right;font-weight:700}
button{margin-top:12px;padding:7px 14px;background:var(--vscode-button-background);color:var(--vscode-button-foreground);border:none;border-radius:4px;cursor:pointer}
</style></head><body>
<h2>Basement Flood Recovery Estimator</h2>
<div class="g">
  <div><label>Basement Area (sq ft)</label><input id="a" type="number" value="700" min="10"></div>
  <div><label>Water Depth (in)</label><input id="d" type="number" value="4" min="0" step="0.5"></div>
  <div><label>Finish Level</label><select id="f"><option value="unfinished">Unfinished</option><option value="partial" selected>Partially Finished</option><option value="finished">Fully Finished</option></select></div>
  <div><label>Pump Rate (GPM)</label><input id="g" type="number" value="25" min="1"></div>
</div>
<label style="margin-top:10px"><input id="s" type="checkbox"> Sewage / Category 3 water involved</label>
<div class="card"><table id="t"></table><button id="c">Copy Markdown Plan</button></div>
<script>
const vscode=acquireVsCodeApi();
const F={unfinished:[.015,.002,3,1],partial:[.045,.007,4,4],finished:[.085,.013,5,8]};
function run(){
  const a=Math.max(10,+document.getElementById("a").value||100), d=Math.max(0,+document.getElementById("d").value||0);
  const fk=document.getElementById("f").value, g=Math.max(1,+document.getElementById("g").value||25), s=document.getElementById("s").checked;
  const [lf,df,bd,rd]=F[fk], gal=+(a*(d/12)*7.48052).toFixed(1), m=s?1.35:1, dd=bd+(d>=6?1:0)+(s?1:0);
  const rows=[["Standing Water",gal.toLocaleString()+" gal ("+Math.round(gal*8.3454).toLocaleString()+" lb)"],["Pump-Out Time","~"+(0.4+gal/(g*60)).toFixed(2)+" hrs"],["Tear-Out Labor","~"+Math.max(1,a*lf*m).toFixed(1)+" hrs ("+Math.max(.3,a*df*m).toFixed(1)+" cu yd)"],["Drying Gear",Math.max(2,Math.ceil(a/55))+" air movers, "+Math.max(55,Math.ceil(((a*7.5)/45)/5)*5)+" PPD dehu"],["Timeline",dd+" drying days (~"+(dd+rd)+" total days)"]];
  document.getElementById("t").innerHTML=rows.map(r=>"<tr><td>"+r[0]+"</td><td>"+r[1]+"</td></tr>").join("");
  return {areaSqFt:a,depthInches:d,finish:fk,pumpGpm:g,sewage:s};
}
document.querySelectorAll("input,select").forEach(e=>e.addEventListener("input",run));
document.getElementById("c").addEventListener("click",()=>vscode.postMessage({type:"copy",input:run()}));
run();
</script></body></html>`;
}

function activate(context) {
  context.subscriptions.push(
    vscode.commands.registerCommand("basementFloodRecovery.open", () => {
      const p = vscode.window.createWebviewPanel("basementFloodRecovery", "Basement Flood Recovery Estimator", vscode.ViewColumn.One, { enableScripts: true });
      p.webview.html = html();
      p.webview.onDidReceiveMessage(async (m) => {
        if (m.type === "copy") {
          await vscode.env.clipboard.writeText(formatMarkdown(estimateRecovery(m.input)));
          vscode.window.showInformationMessage("Copied Markdown recovery estimate.");
        }
      });
    })
  );
}
function deactivate() {}
module.exports = { activate, deactivate };
