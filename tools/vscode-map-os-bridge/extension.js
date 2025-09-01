const vscode = require('vscode');
const WebSocket = require('ws');

function activate(context) {
  let ws;
  function ensureSocket() {
    if (ws && ws.readyState === WebSocket.OPEN) return ws;
    ws = new WebSocket('ws://127.0.0.1:7878');
    ws.on('open', () => console.log('[MapOS] connected'));
    ws.on('error', (e) => console.warn('[MapOS] ws error', e.message));
    ws.on('close', () => console.log('[MapOS] disconnected'));
    return ws;
  }

  const pinCmd = vscode.commands.registerCommand('mapos.pinToMap', async () => {
    const editor = vscode.window.activeTextEditor;
    if (!editor) {
      vscode.window.showWarningMessage('Open a file first to pin it to the map.');
      return;
    }
    const filePath = editor.document.uri.fsPath;
    ensureSocket();
    const label = filePath.split(/\\|\//).pop();
    const msg = JSON.stringify({ command: 'create_marker', drop: 'center', label, path: filePath });
    try {
      ws.send(msg);
      vscode.window.showInformationMessage('Pinned to Map OS: ' + label);
    } catch (e) {
      vscode.window.showErrorMessage('Failed to send to Map OS (is it running?): ' + e.message);
    }
  });

  context.subscriptions.push(pinCmd);
}

function deactivate() {}

module.exports = { activate, deactivate };
