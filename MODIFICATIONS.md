# Modifications

This project is based on PdfCraft by the ArtCraft / storytold team.

Upstream: <https://github.com/storytold/pdfcraft>

PdfCraft is dual-licensed under the MIT License or the Apache License, Version 2.0. Those licenses, `NOTICE`, and the in-code copyright lines are unchanged. The PdfCraft and ArtCraft names and logos are trademarks of their owners and are not used as this fork's product identity.

## Main changes

- User-facing name is **朝晖文档**. The window title, About window, menus, installer product name, Start menu shortcut, and Explorer menu text ("用朝晖文档编辑") use that name. English interface text uses **朝晖文档** as well. The PDF font name written into shaped text is **Zhaohui Docs Shaped Text**, because a PDF name object needs a Latin spelling.
- Executable filenames are `gdd-ai-pdf` and `gdd-ai-pdf-cli`. Cargo package names stay `pdfcraft` and `pdfcraft-cli`.
- Application id is `com.gdd.aipdf` (desktop file, Flatpak id, and the OS window id).
- Windows Installer UpgradeCode is `7C4E9A21-6B38-4F0D-9E15-2A6D8C0F4B73`. Component GUIDs are new so an install cannot replace or be replaced by official PdfCraft:
  - main program: `A91D4E70-3C58-4B6A-8F12-5E7C9B0D2A64`
  - Start menu shortcut: `B2E81F45-7A0C-4D39-96E8-1C4F6A8B3D50`
  - desktop shortcut: `C3F92A56-8B1D-4E4A-A7F9-2D5E7B9C4A61`
  - PDF Explorer menu: `D40A3B67-9C2E-4F5B-B80A-3E6F8CAD5B72`
  - image Explorer menu: `E51B4C78-AD3F-406C-891B-4F70ADB6C883`
- The app icon is the owner's selected mark: a rounded square fading from ink blue through teal to warm orange, with a folded-corner document and a PDF label. It does not include the wordmark under the mark, and it does not use the earlier sunrise drawing. Files are under `assets/app-icon/`.
- Help, About, and the home screen no longer open getartcraft.com or the ArtCraft Discord. They open <https://github.com/huan1992929/gdd-ai-pdf>.
- Update checks use `huan1992929/gdd-ai-pdf` releases instead of `storytold/pdfcraft`, so this build cannot install an official PdfCraft update.
- GitHub Actions no longer request the original authors' signing certificates or notify their release services. Workflow **Windows installer** builds an unsigned Windows x64 MSI and portable zip, and the same for Windows ARM64.

A fresh install starts in Simplified Chinese. Preferences ▸ Interface language switches between the offered languages, including 简体中文 and English. The choice is previewed while the window is open, saved with the other preferences, and restored on the next launch.

Interface catalogs are still read at build time from storytold/craft-i18n when `CRAFT_I18N_DIR` is set (the Windows installer workflow does that). English remains the lookup key. This fork prepends `crates/ui-egui/i18n/zh-hans-overlay.tsv` to the Simplified Chinese catalog. Rows adapted from craft-i18n's `locales/zh-hans/pdfcraft.tsv` (MIT OR Apache-2.0, Copyright 2026 ArtCraft Team and the craft-i18n contributors) only substitute the product name. The other rows were written from the meaning of the English text. Strings the overlay and the pinned catalog both lack stay in English. A build without `CRAFT_I18N_DIR` is still English only, because the overlay is merged into that checkout rather than replacing it.

Rust crate names (`pdfcraft`, `pdfcraft-*`), the `pdfcraft://` automation resources, `PDFCRAFT_*` environment variables, and the XFDF namespace `https://github.com/storytold/pdfcraft#xfdf` are unchanged so existing files and scripts keep working.
