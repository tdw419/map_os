# Map OS Bridge (VS Code)

Minimal VS Code extension to send commands to Map OS over a local WebSocket.

## Install / Run (Dev)
- Open this folder in VS Code
- Run `npm install`
- Press F5 (Run Extension) to launch a dev instance
- Run the command: "Map OS: Pin Current File to Map"

Requires Map OS running with the built‑in WebSocket server on `ws://127.0.0.1:7878`.

## Commands
- `mapos.pinToMap`: sends `{ command: "create_marker", x:0, y:0, label, path }`
  - MVP pins at (0,0). Later, we can send coordinates or ask Map OS to drop at camera center.

## Notes
- This is a minimal bridge to prove the live loop. We can expand with:
  - Move/Delete marker
  - Jump to region / Set camera center
  - Pin file/folder/program tiles
  - Receive events (e.g., selection) back from Map OS
