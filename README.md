# Pelican

***You know our motto - We Deliver! (zipped tag files)***

A desktop GUI utility built in Rust (`eframe`/`egui`, `blam-tags`) for collecting tag dependencies from Halo Editing Kits (MCC), logging them, and packaging them into a `.zip` archive for easy distribution.

## Supported Engines

Pelican supports tag dependency collection across the following MCC engines and editing kit folders; "modified" tags are detected by comparing the last modified year with the stock year for the given kit:

| Engine | Editing Kit Folder Names | Definitions Folder | Stock EK Files Year |
| :--- | :--- | :--- | :--- |
| **Halo CE** | `HCEEK`, `Chelan_1` | `haloce_mcc` | `2001` |
| **Halo 2** | `H2EK` | `halo2_mcc` | `2004` |
| **Halo 3** | `H3EK` | `halo3_mcc` | `2007` |
| **Halo 3: ODST** | `H3ODSTEK` | `halo3odst_mcc` | `2009` |
| **Halo: Reach** | `HREK` | `haloreach_mcc` | `2010` |
| **Halo 4** | `H4EK` | `halo4_mcc` | `2012` |
| **Halo 2: Anniversary MP** | `H2AMPEK` | `halo2amp_mcc` | `2014` |

## Features

* **Multi-root dependency walking:** From one or more root tags added via the file picker or drag-and-drop, this tool traverses referenced tags recursively and discards duplicates.
* **Engine-aware tag reading & group resolution:** Loads per-engine group mappings from `definitions/<engine>/_meta.json` (with fallback to blam-tags's merged table), reads classic Halo CE / Halo 2 tags using JSON tag schemas (`definitions/<engine>/<group>.json`), and reads newer tag formats directly via `blam-tags`.
* **Scenario & engine-specific filtering:**
  * Detects scenario gamemode type (`Solo`, `Multiplayer`, `Survival`) for `.scenario` root tags.
  * Filters `player_representation_block` entries in `globals\globals.globals` for H3 and Reach based on scenario type, so that only the correct bipeds are included.
  * Filters `game_mode_render_model_override` campaign entries in H4/H2AMP when collecting for Multiplayer scenarios to avoid pulling in extra chief tag data.
  * Skips secondary `.scenario` references, ignored directories (`bink\`, `rasterizer\`, `shaders\`), and broad child tags (such as `ai\generic.character`, `ai_globals`, `wave_template` squad templates).
  * Only walks certain references from `globals.globals` and `.model_animation_graph` tags to avoid pulling in the entire tagset.
* **Modified tag detection:** Compares tag file modification timestamps (UTC year) against the engine's stock EK release year to separate modified tags from stock tags.
* **Logs & ZIP output:** Writes sorted dependency lists (`output\<output_name>\<output_name> - all_dependencies.txt` and `output\<output_name>\<output_name> - modified_dependencies.txt`) and builds a `.zip` archive (`output\<output_name>\<output_name> - <all|modified>_dependencies.zip`). Also features an option to include unmodified/stock tags in the archive.
* **Tags-relative zip archive:** Zip file includes all original tag file paths under a top-level `tags` folder, such that sharing the tags is as easy as extracting into the root EK folder.
* **Displays warnings in UI:** When collecting finishes, warnings are shown under a collapsible list. Warnings can include missing tag reports, tag read failures, and more.

## Usage

1. **Make sure the included `definitions` folder is placed alongside the executable** - it will not work without it!
2. Set the engine type from the drop-down list.
3. Click the `Browse...` button, and choose the root EK folder you wish to collect tag dependencies from (e.g. `H3EK`, `H2AMPEK`).
4. Use the `Add...` button to add one or more tag file(s) to get dependencies for. Alternatively, you can drag-and-drop files from Explorer directly into the application. Selected tag files MUST be inside `<EK_FOLDER>/tags`. If you make a mistake, click the `x` on an individual tag path, or use the `Clear all` button to empty the list.
5. Write a friendly name for the output into the `Output name` field. The program will place its output in `output/<output_name>/`. If you do not provide a name, the filename of the first root tag file in the list will be used instead.
6. If you want, check the `Include unmodified (stock) tags in zip` checkbox. **THIS IS OPTIONAL**, and is not recommended for most users - checking this will add every single tag reference to the zip regardless of whether you have modified it or not, ballooning the size greatly.
7. Hit the collect button and wait! Collecting dependencies from `.scenario` tags can take a few dozen seconds to a few minutes (later engines will take longer) - most other tags will have their dependencies collected almost instantaneously.

## Credits

* **Camden (`blam-tags`):** Huge thanks to Camden for creating and maintaining [`blam-tags`](https://github.com/camden-smallwood/blam-tags), which powers Pelican's tag parsing, schema/definition handling, and classic Halo CE / Halo 2 tag support without relying on Ye Olde ManagedBlam via .NET, allowing this program to be truly cross-game-compatible. He has also put together a halo tag [`definitions repository`](https://github.com/camden-smallwood/definitions), which is distributed alongside the executable and allows reading of any engine's tag files.
* **[Halopedia](https://www.halopedia.org/):** For the program icon, which can be found [`here`](https://www.halopedia.org/D77_Pelican#/media/File:Pelican_render.png)
* **Dependencies:** Pelican is built with the following Rust crates:
  * [`blam-tags`](https://github.com/camden-smallwood/blam-tags) — Halo tag file reading, writing, and schema support
  * [`chrono`](https://crates.io/crates/chrono) — Date and time handling for comparing tag modification timestamps against stock EK years
  * [`eframe`](https://crates.io/crates/eframe) — Cross-platform GUI application framework (`egui`)
  * [`image`](https://crates.io/crates/image) — PNG decoding and RGBA icon preparation for the window/taskbar icon
  * [`rfd`](https://crates.io/crates/rfd) — Native folder and file selection dialogs
  * [`serde_json`](https://crates.io/crates/serde_json) — Parsing JSON definition metadata
  * [`thiserror`](https://crates.io/crates/thiserror) — Ergonomic error definitions for tag and dependency analysis errors
  * [`zip`](https://crates.io/crates/zip) — Creating `.zip` archives of collected dependency tags
  * [`winres`](https://crates.io/crates/winres) *(build dependency)* — Embedding the Windows `.ico` resource into the executable on Windows

## Disclaimer & License

Pelican is a community-made modding utility and is **not** affiliated with, endorsed by, or associated with 343 Industries, Halo Studios, Bungie, or Microsoft. *Halo* and related marks are trademarks of their respective owners.

### License

This project is licensed under the **GNU General Public License v3.0 (GPL-3.0)** — see the [LICENSE](./LICENSE) file for details.
