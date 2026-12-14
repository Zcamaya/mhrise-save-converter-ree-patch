# MHRise Save Converter

## Ree compatibility and talisman export

This project is a fork of [jinghaihan/mhrise-save-converter](https://github.com/jinghaihan/mhrise-save-converter). The upstream converter does not read some saves edited by Ree Save Editor; this fork adds a compatibility path for legacy Ree Save Editor Citrus data. It is tried only after normal decryption fails and still requires the save's block hashes to validate.

This fork also adds a readable talisman (charm) exporter for Nintendo Switch and Steam saves. It exports skill names, skill points, and decoration-slot sizes for a selected character.

This is an unofficial community patch, not affiliated with Capcom, the Ree Save Editor authors, or the upstream converter maintainers. See [steam-resigning.md](docs/steam-resigning.md) for details. The upstream MIT license is retained in [LICENSE](LICENSE).

Convert *Monster Hunter Rise* saves between Nintendo Switch and Steam, transfer Steam saves between accounts, and manage hunters: move, delete, rename, export, and import.

<table>
  <tr>
    <td width="50%"><img src="docs/convert.png" alt="Convert save, light appearance"></td>
    <td width="50%"><img src="docs/slots.png" alt="Manage slots, dark appearance"></td>
  </tr>
</table>

## Download

Get the latest package from [Releases](https://github.com/jinghaihan/mhrise-save-converter/releases) and open `mhrise-save-converter-gui`.

Supported platforms: Windows 10+.

> [!WARNING]
> Back up your saves and disable Steam Cloud while testing. Switch → Steam has been verified in-game; Steam → Steam has not been fully verified in-game. Steam → Switch, slot deletion, hunter import, and renaming still need in-game verification.

## Convert saves

1. Open **Convert save** and choose the source save folder.
2. Choose the destination platform and its existing save folder under **Target save**. This is a reference save, not the output folder.
3. Enter the SteamID64 fields shown for Steam accounts. SteamID64 is the account's 17-digit numeric ID, not its display name.
4. Choose an **Output folder**, then click **Convert save**.

A target save is required for Steam → Switch and recommended when converting to Steam. If you omit a Steam target save, set the destination Curve Index under **Advanced**.

Source and target saves remain unchanged. Existing output files require confirmation before replacement; unrelated files are kept.

## Character-slot management

1. Open **Manage slots**, choose the complete source save folder, and enter its SteamID64 if it is a Steam save.
2. Click **Read save** to display all three slots.
3. Use **↑ / ↓** to move a character, edit its name to rename it, or use **Delete** to mark a slot empty. Other characters do not shift when deleting.
4. Choose a new output folder that does not already exist, then click **Save slots**.

The original save remains unchanged. Click **Read save** again to discard unsaved changes.

Use **Export** in a slot's **Actions** to save that character and its album as a portable `.hunter` ZIP package. The package is not encrypted; sharing it shares the character data.

Use **Export talismans as text** in a slot's **Actions** to export its charms to a readable `.txt` file. The file contains one comma-separated row per talisman in this format:

```text
Skill1,Points1,Skill2,Points2,Slot1,Slot2,Slot3
Wirebug Whisperer,3,Steadiness,2,3,2,0
```

The slot values are decoration-slot sizes; `0` means no slot. The source save is unchanged, and an existing export file is not overwritten.

Open the destination save in **Manage slots**, choose a new output folder, then use **Import** on an empty or occupied slot. Confirm replacement if occupied. Imports support the same platform and rebind Steam hunters to the destination account. Other characters stay unchanged.

## More help

- [CLI commands, Steam IDs, and save locations](docs/cli.md)
- [Supported save files](docs/save-structure.md)

## Credits and license

Format research: [kvasszn/ree-save-editor](https://github.com/kvasszn/ree-save-editor).

[MIT](LICENSE) © [jinghaihan](https://github.com/jinghaihan)
