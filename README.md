# timphop

A lightweight, macOS-inspired dock and optional top menu bar for Windows 10 and 11.

![Before and After: Default Windows Taskbar vs timphop Dock](assets/screenshots/before-after.png)

## Prerequisites

- Windows 10 or 11
- [Rust](https://rustup.rs/) (edition 2024 toolchain)
- [Node.js](https://nodejs.org/)
- [Git](https://git-scm.com/)

## Build from Source

```powershell
git clone https://github.com/sparshy597-arch/timphop.git
cd timphop

# Build the Settings UI frontend
cd apps/settings
npm install
npm run build
cd ../..

# Build the Dock and Settings executables
cargo build --release -p timphop -p timphop-settings
```

Place `target\release\timphop.exe` and `target\release\timphop-settings.exe` in the same folder and run `timphop.exe`.

## How to Use

### Starting & Stopping
- **Launch the dock:** Double-click `timphop.exe` (or run `.\timphop.exe` in PowerShell). It starts the dock, hides the Windows taskbar, and launches a watchdog process to restore the taskbar if the dock exits unexpectedly.
- **Open Settings:** Open the system menu and select **timphop Settings…** to customize dock position, magnification, appearance, pinned folders, wallpaper, weather, and startup options.
- **Quit the dock:**
  ```powershell
  .\timphop.exe --quit
  ```
- **Quit and restore the Windows taskbar:**
  ```powershell
  .\timphop.exe --restore
  ```

### CLI Commands

| Command | Description |
| --- | --- |
| `timphop.exe` | Starts or recovers the dock |
| `timphop.exe --quit` | Closes the running dock |
| `timphop.exe --restore` | Closes the dock and restores the Windows taskbar |
| `timphop.exe --autostart on` | Enables launching timphop automatically when you sign in |
| `timphop.exe --autostart off` | Disables launching timphop on sign-in |
| `timphop.exe --remove-claude-hooks` | Removes Claude hook entries added by timphop |

### Dock Tips
- **Pin & reorder apps:** Drag apps onto the dock or rearrange pinned icons directly.
- **Group apps:** Drag one pinned icon onto another to create a group; click it to expand and drag an icon out to ungroup.
- **Window previews:** Hover over a running app to preview its open windows and click one to switch to it.
- **Folders:** Use the folder menu options (**Change Folder…**, **Remove from Dock**) to manage pinned folders.

## Configuration & Logs

- **Settings file:** `%APPDATA%\Timphop\config.json`
- **Log file:** `%LOCALAPPDATA%\Timphop\timphop.log`

## Troubleshooting

- If the Windows taskbar doesn't reappear after closing or crashing, run:
  ```powershell
  .\timphop.exe --restore
  ```
- Check `%LOCALAPPDATA%\Timphop\timphop.log` for runtime errors.

## License

MIT License — see [LICENSE](LICENSE).

Based on the MIT-licensed [Muelle](https://github.com/crafter-station/Muelle) project.
