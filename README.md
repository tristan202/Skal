# Skal

A small SSH client with tabs, an editable server list, file transfer and server status – inspired by Termius. Built with Tauri, xterm.js and russh, so it doesn't depend on PuTTY – and the installer is small.

<img width="952" height="596" alt="{38E9E5EB-4A35-4912-B286-BDA0C8511E2D}" src="https://github.com/user-attachments/assets/4c48bdab-0b0c-47db-805b-fffb0c92d886" /><img width="952" height="596" alt="{12DACB85-8B44-4010-89D8-B888C5C0824E}" src="https://github.com/user-attachments/assets/19458528-97f9-466c-b195-cb9a126e3c3e" />


## Getting started

Requires Node.js 18 or newer and Rust (stable) with the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```
npm install
npm start
```

Build the Windows installer (ends up in `src-tauri/target/release/bundle/nsis`):

```
npm run dist
```

The build also signs the update files that the app's auto-updater downloads, so it needs the private signing key: set `TAURI_SIGNING_PRIVATE_KEY` to the key file (or its contents) before building. Without the key, build with `npm run tauri -- build --config "{\"bundle\":{\"createUpdaterArtifacts\":false}}"`. The public key is in `src-tauri/tauri.conf.json`; a release needs the installer, its `.sig` file and a `latest.json` uploaded to GitHub.

To sign `Skal.exe` and the installer with a code-signing certificate (so Windows SmartScreen doesn't warn about an unknown publisher), set `SKAL_SIGN_CMD` to the signing command with `%1` where the file goes, for example `signtool sign /fd sha256 /tr http://timestamp.digicert.com /td sha256 /a "%1"`. Without it the build skips signing. See `scripts/sign.mjs`.

## Features

- Server list with groups, search, colors and notes. Create, edit, duplicate and delete servers from the panel on the right or by right-clicking. Double-click to connect.
- Multiple sessions in tabs, including several to the same server (Ctrl+Shift+D). Typing `exit` closes the tab. If the connection drops, Skal reconnects by itself (after 2, 5, 10, 30 and then every 60 seconds), or press Enter to reconnect right away. It doesn't retry after a login or host key error.
- Tabs that were open when Skal closed are opened again at the next start, including split screen and the file view.
- Jump host (ProxyJump): in the editor, choose another server to connect through, e.g. a bastion. Jump hosts can be chained. `ProxyJump` in `~/.ssh/config` is imported.
- Port forwarding per server, one per line in the editor: `L 8080:localhost:80` (a local port to the server), `R 9000:localhost:3000` (a server port to this PC) and `D 1080` (a SOCKS5 proxy). They start when you open a terminal to the server and stop when it closes; the terminal shows which ones are running. Local ports only listen on 127.0.0.1.
- Local terminal (Ctrl+Shift+T, or the terminal button in the tab bar): PowerShell, PowerShell 7, Command Prompt or WSL in a tab next to your SSH sessions.
- Find in the terminal output (Ctrl+Shift+G, or right-click the tab): Enter/F3 and Shift+Enter/Shift+F3 jump between matches.
- Log a session to a text file (right-click the tab → **Log session to file …**). Colour codes are removed. The tab shows a red dot while it logs.
- Light or dark theme (gear button → **Light theme**), with the same colours as Torrentry. The terminal's default "Skal" colour theme follows it.
- Terminal settings (gear button → **Terminal …**): font, font size, colour theme and how many lines you can scroll back. Ctrl + plus/minus changes the font size, Ctrl+0 resets it.
- Log in with a password, private key or SSH agent (Pageant or the Windows OpenSSH agent). If the server asks for more, such as a one-time code (2FA), Skal shows its question; the saved password is filled in by itself. Keys can be OpenSSH, PEM, PKCS#8 or PuTTY .ppk (v2 and v3). If a passphrase is missing, you'll be prompted.
- Passwords are encrypted with Windows' DPAPI, tied to your user account. Passwords saved by the old Electron version are converted automatically.
- Host key checking with "trust on first use" and a clear warning if a server's key changes.
- Quick connect: type `user@host` or `user@host:2222` in the search field and press Enter.
- PuTTY habits: select text to copy, right-click to paste.
- Import servers from `~/.ssh/config` and PuTTY's saved sessions (**Import …** on the Hosts page). Passwords are not imported.
- Groups: right-click a server to move it to another group; right-click a group heading to rename it or connect to every server in it.
- One-click SSH key login: right-click a server that uses a password and choose **Set up SSH key login**. Skal creates `~/.ssh/id_ed25519` if it doesn't exist, adds the public key to the server's `authorized_keys`, checks that it works and switches the server to key login.
- Split screen (Ctrl+Shift+E): a second session to the same server side by side with the first.
- Snippets (Ctrl+Shift+S or the `</>` button): saved commands you can insert into the terminal, optionally followed by Enter.
- Type to several tabs at once (Ctrl+Shift+B, or right-click a tab): useful for updating several servers together. Tabs that receive the input are marked ⇶ with a yellow frame.
- Quick actions on each server (right-click → **Quick actions**): processes, system log, Docker containers, disk usage, package updates and restart. Each opens a new tab and runs the command there, so `sudo` prompts work as usual. Your snippets are listed there too.
- Tray icon: minimizing or closing the window hides Skal in the system tray, where sessions and alerts keep running. Click the icon to bring it back; right-click → **Quit** to exit. Both can be turned off with the gear button at the bottom of the sidebar. Only one copy of Skal runs at a time: starting it again brings the running window forward instead (also from the tray). This can be turned off in the gear menu and takes effect at the next start.
- Wake-on-LAN: give a server its MAC address in the editor, then right-click it → **Wake up**. The packet is broadcast on every network adapter on the PC.
- Backup (gear button → **Export backup …**): servers with their saved passwords, known host keys, snippets and settings in one file, encrypted with a password you choose (AES-256-GCM, PBKDF2). **Import backup …** on another PC merges it in.
- Automatic updates: Skal checks GitHub for a new version at startup and every 6 hours and asks before installing it. The automatic check can be turned off with the gear button, which also has **Check for updates now**.

### Files (dual-pane, like Total Commander / mc)

Switch between **Terminal** and **Files** in the top right of a session, or press Ctrl+Shift+F. The left side is this computer, the right side is the server. The file manager uses the session's connection, so there's no need to log in again.

| Key | Action |
|---|---|
| Tab | Switch side |
| Up/Down, PgUp/PgDn, Home/End | Move the cursor |
| Enter / double-click | Open folder or file |
| Backspace | Go up one folder |
| Space / Insert | Select and move on (Shift+arrow also selects) |
| Ctrl+A / Escape | Select all / clear selection |
| Type letters | Jump to a file starting with them |
| F2 (or Shift+F6) | Rename |
| F4 | Open. A server file opens in your default program and is uploaded automatically every time you save |
| F5 | Copy selected to the other side |
| F6 | Move selected to the other side |
| F7 | New folder |
| F8 / Delete | Delete (locally: to the Recycle Bin) |
| Ctrl+R / Ctrl+H | Refresh / show hidden files |

Drag selected files from one side to the other to copy (hold Shift to move), drop them on a folder to put them inside it, or drag files in from Explorer to the server side. If an item already exists, you can choose Overwrite, Skip or Cancel. Transfers show progress and speed and can be cancelled. Click the column headers to sort. Both sides remember the last folder (the server side per server).

### Online dot

Each card on the Hosts page has a dot next to its name: green when the server's SSH port responds, red when it's down or not responding, and gray while checking. Hover over the dot for response time or error. No login takes place – Skal just reads the server's SSH greeting – so it also works for servers without a saved password. The check runs at most every 3 minutes and only while the page is open; if you have a session open, or server status already shows the server is running, no extra check is made. On the server it shows up as a short "Connection closed … [preauth]" line in the log.

### Server status

The Hosts page shows CPU, RAM, disk, load, uptime and operating system for Linux servers, refreshed every 10 seconds while the page is open. Hover over a gauge for details (all disks, swap, load averages).

If you have a session open to the server, it's used. Otherwise Skal keeps a quiet background connection open as long as the page is shown; it closes after 3 minutes of inactivity. Background connections never prompt for anything, so the server must have a saved login (password, key or agent), and its host key must have been accepted during an earlier connection. Can be turned off with **Server status** at the top of the page.

### Alerts

Turn on **Alerts** on the Hosts page to get a Windows notification when a server goes offline or comes back, when a disk passes 90 %, or when the 5-minute load average is above 1.5 per core. With alerts on, Skal checks every server once a minute in the background, also while you're working in a tab or the window is minimized. Disk and load alerts need server status to work for the server (saved login); offline alerts work for every server.

## Languages

Skal is available in Danish, English, German, French, Italian, Spanish and Swedish. On first launch it uses the Windows language (English if it isn't one of the seven). Change it with the gear button at the bottom of the sidebar – it takes effect immediately, including in open sessions, dialogs and error messages.

All strings live in `renderer/strings.js` with the seven languages side by side. To add a new language, give every string a translation and add the language to `LANGS` and `LOCALES` at the top of the file.

## Shortcuts

| Shortcut | Action |
|---|---|
| Ctrl+Shift+H | Show hosts / search field |
| Ctrl+Shift+N | New host |
| Ctrl+Tab / Ctrl+Shift+Tab | Next / previous tab |
| Ctrl+Shift+W | Close tab |
| Ctrl+Shift+D | Duplicate session |
| Ctrl+Shift+F | Switch between terminal and files |
| Ctrl+Shift+E | Split screen with a new session |
| Ctrl+Shift+S | Snippets |
| Ctrl+Shift+B | Type to several tabs (on/off) |
| Ctrl+Shift+G | Find in terminal |
| Ctrl+Shift+T | New local terminal |
| Ctrl + plus / minus / 0 | Font size larger / smaller / reset |
| Ctrl+Shift+C / V | Copy / paste |
| Middle-click on tab | Close tab |

## Where data is stored

`hosts.json`, `known_hosts.json` and `snippets.json` are stored in `%APPDATA%\Skal`. The installed version lives in `%LOCALAPPDATA%\Skal`.

## Structure

- `src-tauri/src/`: the Rust backend
  - `lib.rs`: app setup and the host list
  - `store.rs`: storage and password encryption
  - `ssh.rs`: SSH connections, login, host key checking and terminal sessions
  - `sftp.rs`: file transfer and editing of server files
  - `import.rs`: import from `~/.ssh/config` and PuTTY
  - `keys.rs`: SSH key creation and installation on a server
  - `pty.rs`: local terminal tabs (ConPTY)
  - `log.rs`: session logging
  - `backup.rs`: encrypted backup export and import
  - `wol.rs`: Wake-on-LAN
  - `fwd.rs`: port forwarding and the SOCKS proxy
  - `local.rs`: the local side of the file manager
  - `status.rs`: server status and the online dot
- `renderer/`: the user interface (`api.js` is the bridge to the backend; `renderer.js`, `commander.js`, `strings.js` with all strings, HTML and CSS)

## License

Skal is free software, licensed under the [GNU General Public License v3.0](LICENSE) or (at your option) any later version.
