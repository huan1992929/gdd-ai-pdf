# Modifications

This project is based on PdfCraft by the ArtCraft / storytold team.

Upstream: <https://github.com/storytold/pdfcraft>

PdfCraft is dual-licensed under the MIT License or the Apache License, Version 2.0. The code licenses, upstream notices and in-code copyright lines are retained; this edition documents its new icon separately in `NOTICE`. The PdfCraft and ArtCraft names and logos are trademarks of their owners and are not used as this fork's product identity.

## Antao edition

The `antao-brand` branch contains 安道文档, a PDF workbench edition for 安道设计. It has independent Windows installers, registry entries and profile directories. The original app in `main` and GDD app in `gdd-brand` are maintained separately.

## Main changes

- User-facing name is **安道文档**. The window title, About window, menus, installer product name, Start menu shortcut, and Explorer menu text ("用安道文档编辑") use that name. English interface text uses **安道文档** as well.
- Cargo builds `gdd-ai-pdf` and `gdd-ai-pdf-cli`. The Windows package distributes `antao-docs.exe` and `antao-docs-cli.exe`. Cargo package names stay `pdfcraft` and `pdfcraft-cli`.
- Application id is `com.antao.docs` (desktop file, Flatpak id, and the OS window id).
- Windows Installer UpgradeCode is `F085BD26-BD3C-4E78-AB6F-6147197D8A00`. Component GUIDs are new so an install cannot replace or be replaced by official PdfCraft:
  - main program: `F085BD26-BD3C-4E78-AB6F-6147197D8A01`
  - Start menu shortcut: `F085BD26-BD3C-4E78-AB6F-6147197D8A02`
  - desktop shortcut: `F085BD26-BD3C-4E78-AB6F-6147197D8A03`
  - PDF Explorer menu: `F085BD26-BD3C-4E78-AB6F-6147197D8A04`
  - image Explorer menu: `F085BD26-BD3C-4E78-AB6F-6147197D8A05`
- The product icon is an original folded-page glyph, not an official corporate mark. See `assets/app-icon/README.md` for artwork credits.
- The window, home screen, Help menu and About window do not offer Discord, community, website, GitHub, release, source or issue links.
- The Windows installer points to the Antao build artifacts, not the shared repository's release page.
- GitHub Actions no longer request the original authors' signing certificates or notify their release services. Workflow **Windows installer** builds an unsigned Windows x64 MSI and portable zip, and the same for Windows ARM64.

A fresh install starts in Simplified Chinese. Preferences ▸ Interface language switches between the offered languages, including 简体中文 and English. The choice is previewed while the window is open, saved with the other preferences, and restored on the next launch.

Interface catalogs are still read at build time from storytold/craft-i18n when `CRAFT_I18N_DIR` is set (the Windows installer workflow does that). English remains the lookup key. This fork prepends `crates/ui-egui/i18n/zh-hans-overlay.tsv` to the Simplified Chinese catalog. Rows adapted from craft-i18n's `locales/zh-hans/pdfcraft.tsv` (MIT OR Apache-2.0, Copyright 2026 ArtCraft Team and the craft-i18n contributors) only substitute the product name. The other rows were written from the meaning of the English text. Strings the overlay and the pinned catalog both lack stay in English. A build without `CRAFT_I18N_DIR` is still English only, because the overlay is merged into that checkout rather than replacing it.

Rust crate names (`pdfcraft`, `pdfcraft-*`), the `pdfcraft://` automation resources, `PDFCRAFT_*` environment variables, and the XFDF namespace `https://github.com/storytold/pdfcraft#xfdf` are unchanged so existing files and scripts keep working.
