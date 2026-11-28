# Nova Explorer

Nova Explorer is a Windows desktop search tool built with PyQt6. It detects logical drives, recursively scans files and folders, streams results into a dark-themed table, supports cancellation, persists a SQLite index, and performs safe file actions such as open, reveal in Explorer, and copy path.

## Install

```powershell
python -m pip install -r requirements.txt
```

## Run

```powershell
python main.py
```

## Generate icon

```powershell
python tools/make_icon.py
```

## Tests

```powershell
python -m pytest
```

## Build standalone executable

```powershell
pyinstaller --noconfirm --clean --onefile --windowed --name "NovaExplorer" --icon "assets\nova.ico" --manifest "app.manifest" main.py
```

If `pyinstaller` is not available as a console command, use:

```powershell
python -m PyInstaller --noconfirm --clean --onefile --windowed --name "NovaExplorer" --icon "assets\nova.ico" --manifest "app.manifest" main.py
```

Output:

```text
dist\NovaExplorer.exe
```

## Settings

Settings are stored through `QSettings` under `Nova/NovaExplorer`.

The SQLite index is stored at:

```text
%LOCALAPPDATA%\NovaExplorer\index.db
```

## Search behavior

- Recursive traversal uses iterative scanning and cancellation events.
- Long paths are prefixed with `\\?\` when needed.
- Permission errors, missing drives, and traversal errors are reported instead of stopping the scan.
- Symlinks and junctions are not followed by default.
- Depth labels use:
  - `0 = Root`
  - `1 = Direct`
  - `2+ = Level n`
