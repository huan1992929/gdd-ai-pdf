# 安道文档

安道版在 `antao-brand` 分支维护；`main` 为朝晖文档，`gdd-brand` 为 GDD 文档。

安道文档 is a modified version of [PdfCraft](https://github.com/storytold/pdfcraft), an open-source PDF viewer and editor by the ArtCraft / storytold team.

This fork changes the user-facing name, icons, installer identity, and update target. The PDF engine is the upstream code. Internal Rust crate names stay `pdfcraft-*` so the build still matches the upstream layout.

## License

PdfCraft, and this fork, are dual-licensed under either of

- the MIT License ([LICENSE-MIT](LICENSE-MIT))
- the Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))

at your option. Copyright notices are kept. See [NOTICE](NOTICE) and [MODIFICATIONS.md](MODIFICATIONS.md).

The PdfCraft and ArtCraft names and logos are trademarks of their owners. They are not part of this fork's user interface. This repository does not use the names Photoshop, Acrobat, or Adobe as a product name.

## What you can do

Open, read, and edit PDF documents. The desktop app, the `gdd-ai-pdf-cli` command-line tool, and the automation interface share one engine.

## Build

The desktop app and the command-line tool:

```sh
cargo build -p pdfcraft -p pdfcraft-cli
```

The package names stay `pdfcraft` and `pdfcraft-cli`. The programs they produce are `gdd-ai-pdf` and `gdd-ai-pdf-cli`.

The Windows package contains `antao-docs.exe` and `antao-docs-cli.exe`. Windows installers (MSI and portable zip) are built with `packaging/windows/package.ps1`. GitHub Actions workflow **Windows installer** can build the x64 and ARM64 packages. Those builds are unsigned.

## Upstream

Original project: <https://github.com/storytold/pdfcraft>

Changes made in this fork are listed in [MODIFICATIONS.md](MODIFICATIONS.md).
