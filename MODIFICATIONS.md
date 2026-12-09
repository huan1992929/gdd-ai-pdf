# Modifications

This project is based on PdfCraft by the ArtCraft / storytold team.

Upstream: <https://github.com/storytold/pdfcraft>

PdfCraft is dual-licensed under the MIT License or the Apache License, Version 2.0. Those licenses, `NOTICE`, and the in-code copyright lines are unchanged. The PdfCraft and ArtCraft names and logos are trademarks of their owners and are not used as this fork's product identity.

## GDD edition

The `gdd-brand` branch contains GDD 文档, branded for 浙工大设计院. The app uses the authorized official GDD mark with the label 文档, documented in `assets/app-icon/README.md`. The Windows installer and portable package use `gdd-docs.exe` and `gdd-docs-cli.exe`, and the installer has an independent upgrade code and Windows shell registrations.

## Main changes

- User-facing name is **GDD 文档**. The window title, About window, menus, installer product name, Start menu shortcut, and Explorer menu text ("用GDD 文档编辑") use that name. English interface text uses **GDD 文档** as well. The PDF font name written into shaped text is **Zhaohui Docs Shaped Text**, because a PDF name object needs a Latin spelling.
- Cargo builds `gdd-ai-pdf` and `gdd-ai-pdf-cli`. The Windows package distributes `gdd-docs.exe` and `gdd-docs-cli.exe`. Cargo package names stay `pdfcraft` and `pdfcraft-cli`.
- Application id is `com.gdd.aipdf` (desktop file, Flatpak id, and the OS window id).
- Windows Installer UpgradeCode is `8A045BE2-6AF3-4114-B160-C4059CD1301A`. Component GUIDs are new so an install cannot replace or be replaced by official PdfCraft:
  - main program: `8BAAEBBB-D360-416C-9047-CC772436BD54`
  - Start menu shortcut: `186A018B-D74D-4CC2-AA44-457898C94A6F`
  - desktop shortcut: `1A380801-577C-4CDA-9F67-0580B42BCF90`
  - PDF Explorer menu: `A228ECAB-5A5C-41D9-A4D6-180BFA4D6FC9`
  - image Explorer menu: `A825FDAB-75CD-4E3E-8D61-8BAFA9EA50C3`
- The app icon pairs the official GDD mark with the product label 文档. See `assets/app-icon/README.md` for artwork credits.
- The window, home screen, Help menu and About window do not offer Discord, community, website, GitHub, release, source or issue links.
- Update checks use `huan1992929/gdd-ai-pdf` releases instead of `storytold/pdfcraft`, so this build cannot install an official PdfCraft update.
- GitHub Actions no longer request the original authors' signing certificates or notify their release services. Workflow **Windows installer** builds an unsigned Windows x64 MSI and portable zip, and the same for Windows ARM64.

A fresh install starts in Simplified Chinese. Preferences ▸ Interface language switches between the offered languages, including 简体中文 and English. The choice is previewed while the window is open, saved with the other preferences, and restored on the next launch.

Interface catalogs are still read at build time from storytold/craft-i18n when `CRAFT_I18N_DIR` is set (the Windows installer workflow does that). English remains the lookup key. This fork prepends `crates/ui-egui/i18n/zh-hans-overlay.tsv` to the Simplified Chinese catalog. Rows adapted from craft-i18n's `locales/zh-hans/pdfcraft.tsv` (MIT OR Apache-2.0, Copyright 2026 ArtCraft Team and the craft-i18n contributors) only substitute the product name. The other rows were written from the meaning of the English text. Strings the overlay and the pinned catalog both lack stay in English. A build without `CRAFT_I18N_DIR` is still English only, because the overlay is merged into that checkout rather than replacing it.

Rust crate names (`pdfcraft`, `pdfcraft-*`), the `pdfcraft://` automation resources, `PDFCRAFT_*` environment variables, and the XFDF namespace `https://github.com/storytold/pdfcraft#xfdf` are unchanged so existing files and scripts keep working.
