<div align="center">
  <img src="helion-docs.svg" width="80" alt="">
  <h1>Helion Docs</h1>
  <p><strong>Documents · Linux x86_64</strong><br>1.0.0-rc.6 · Rust · GTK 4 · libadwaita</p>
</div>

<p align="center"><a href="README.md">Español</a> · <strong>English</strong> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

Write reports with styles, tables and page breaks. Edit DOCX files and export to PDF. You can create and save files offline. Synchronization and external services require network access.

[Editable example · DOCX](showcase/en/report.docx) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.en.md) · [Detailed guide (ES)](MANUAL.md) · [Installation](#install) · [Build and test](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/en/dark/docs.webp">
  <img src="showcase/en/light/docs.webp" width="100%" alt="Annual report with regional sales and a column chart">
</picture>

## Editable example

Open the report and switch between A4, Letter and Legal. Check page breaks in the thumbnails before saving a PDF.

## Compatibility · Microsoft Word

**DOCX · PDF** · Binary DOC, ODT and encrypted documents are unsupported.

[DOCX](Tablas.docx) · [PDF](Tablas.pdf) · [Revision.docx](Revision.docx) · [Revision.pdf](Revision.pdf) (ES)

## Helion Core

Choose a template or open a recent file. The applications share startup and print settings.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Choose what the agent can read and review suggestions before applying them. A remote agent provider may receive the text and files you share. Check permissions before connecting.

<a name="install"></a>

## Installation

These release candidates are in private testing. Work on copies of your files.

**AppImage** · Allow execution in file properties, then double-click the file.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.6-x86_64.flatpak
```

GNOME 51 is installed separately if needed. Sandboxing may restrict local agents and shared folders. If you received a TAR archive, extract it first. Local packages are unsigned.

<a name="build"></a>

## Build and test

Building requires access to the app repository and Helion Core.

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-docs.git
cd helion-docs
cargo build --release --locked
cargo test --locked
```

[Detailed guide (ES)](MANUAL.md) · [ATAJOS.md](ATAJOS.md) · [VALIDACION.md](VALIDACION.md) · [RENDIMIENTO.md](RENDIMIENTO.md) · [ROADMAP.md](ROADMAP.md)

## Repositories

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.en.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.en.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.en.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.en.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.en.md) · [Helion Core](https://github.com/exo273/helion-core)

How does Helion handle your files? Start with the samples. If something changes, share your version, distribution and steps to reproduce it with fictional data.

[GitHub Issues](https://github.com/exo273/helion-docs/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-docs.svg) · [Sticker](helion-docs-sticker.svg)
