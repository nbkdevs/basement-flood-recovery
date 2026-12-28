const vscode = require("vscode");
function activate(context) {
  context.subscriptions.push(vscode.commands.registerCommand("basementRecovery.open", () => {
    const p = vscode.window.createWebviewPanel("basementRecovery", "Basement Flood Recovery Estimator", vscode.ViewColumn.One, { enableScripts: true });
    p.webview.html = '<!doctype html><html><body style="font-family:system-ui;padding:18px;background:#162c38;color:#f4f8f9;"><h2 style="color:#2dd4bf;margin-top:0;">Basement Flood Recovery Estimator</h2><p>Area (sq ft): <input id="a" type="number" value="800"> Depth (in): <input id="d" type="number" value="4"></p><div id="o" style="padding:12px;background:#1f3b4a;border-radius:8px;"></div><script>function u(){const a=Math.max(10,Number(document.getElementById("a").value)||0),d=Math.max(0,Number(document.getElementById("d").value)||0),g=Math.round(a*(d/12)*7.48052);document.getElementById("o").textContent="Standing water: "+g.toLocaleString()+" gal | Est. pump-out: "+((g/1500)+0.5).toFixed(1)+" hrs | Drying: "+(d>=6?7:d>=2?6:5)+" days";}["a","d"].forEach(i=>document.getElementById(i).addEventListener("input",u));u();</script></body></html>';
  }));
}
function deactivate() {}
module.exports = { activate, deactivate };
