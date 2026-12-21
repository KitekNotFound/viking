# VIking: where its files go

VIking keeps its files off a full system drive. In order, the first one that applies wins:

| Order | Rule | Example |
|---|---|---|
| 1 | The folders chosen in the launcher (Game tab: **Data Directory**, **Shader Cache Directory**), or `LARP_DATA_DIR` / `LARP_CACHE_DIR` | any folder |
| 2 | A portable install: `data` / `cache` folders that already exist beside `viking.exe` (or the launcher) | `D:\VIking\cache` |
| 3 | `VIKING_HOME`, an absolute folder | `VIKING_HOME=E:\VIkingFiles` |
| 4 | `<drive>:\VIking-data` on the drive VIking is installed on, unless that is the system drive | `D:\VIking-data` |
| 5 | The usual per-user folder (`%LOCALAPPDATA%\larp`, `%APPDATA%\app.viking.launcher`) | `C:\Users\...` |

In the storage folder of rules 3 and 4:

- `launcher\`: launcher settings (`launcher-config.json`) and the interface's WebView2 data
- `data\`: saves, `settings.ini`, bindings, logs
- `cache\`: translated shaders, pipeline cache, prepared images, DirectStorage results

The launcher keeps a configuration it already has in `%APPDATA%` instead of starting over. To
move it, pick the folders in the Game tab, or move `launcher-config.json` into the storage
folder's `launcher\`.

## What stays on the system drive

- A few small lock files of the launcher's single-instance check (`%LOCALAPPDATA%\app.viking.launcher\instance`).
- The graphics driver's own shader caches (`%LOCALAPPDATA%\NVIDIA\DXCache`, `D3DSCache`). The driver
  owns these, not VIking. To move them, use the driver's settings or a folder junction while the
  game is closed.
