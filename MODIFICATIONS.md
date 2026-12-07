# Modifications

This project is based on PdfCraft by the ArtCraft / storytold team.

Upstream: <https://github.com/storytold/pdfcraft>

PdfCraft is dual-licensed under the MIT License or the Apache License, Version 2.0. Those licenses, `NOTICE`, and the in-code copyright lines are unchanged. The PdfCraft and ArtCraft names and logos are trademarks of their owners and are not used as this fork's product identity.

## Main changes

- User-facing name is **gdd AI pdf**. The window title, About window, menus, installer, Start menu shortcut, and Explorer menu text ("Edit with gdd AI pdf") use that name.
- Executable filenames are `gdd-ai-pdf` and `gdd-ai-pdf-cli`. Cargo package names stay `pdfcraft` and `pdfcraft-cli`.
- Application id is `com.gdd.aipdf` (desktop file, Flatpak id, and the OS window id).
- Windows Installer UpgradeCode is `7C4E9A21-6B38-4F0D-9E15-2A6D8C0F4B73`. Component GUIDs are new so an install cannot replace or be replaced by official PdfCraft:
  - main program: `A91D4E70-3C58-4B6A-8F12-5E7C9B0D2A64`
  - Start menu shortcut: `B2E81F45-7A0C-4D39-96E8-1C4F6A8B3D50`
  - desktop shortcut: `C3F92A56-8B1D-4E4A-A7F9-2D5E7B9C4A61`
  - PDF Explorer menu: `D40A3B67-9C2E-4F5B-B80A-3E6F8CAD5B72`
  - image Explorer menu: `E51B4C78-AD3F-406C-891B-4F70ADB6C883`
- The upstream icon and `docs/brand/` were removed. The icon is a solid blue square with the letter G.
- Help, About, and the home screen no longer open getartcraft.com or the ArtCraft Discord. They open <https://github.com/huan1992929/gdd-ai-pdf>.
- Update checks use `huan1992929/gdd-ai-pdf` releases instead of `storytold/pdfcraft`, so this build cannot install an official PdfCraft update.
- GitHub Actions no longer request the original authors' signing certificates or notify their release services. Workflow **Windows installer** builds an unsigned Windows x64 MSI and portable zip, and the same for Windows ARM64.

Interface catalogs are not stored in this repository. They are read at build time from storytold/craft-i18n when `CRAFT_I18N_DIR` is set (the Windows installer workflow does that). English is the lookup key. Where a catalog still has a translation for the old product name, the new English key is shown instead, including in Simplified Chinese and Traditional Chinese.

Rust crate names (`pdfcraft`, `pdfcraft-*`), the `pdfcraft://` automation resources, `PDFCRAFT_*` environment variables, and the XFDF namespace `https://github.com/storytold/pdfcraft#xfdf` are unchanged so existing files and scripts keep working.
