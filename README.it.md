<div align="center">
  <img src="helion-docs.svg" width="80" alt="">
  <h1>Helion Docs</h1>
  <p><strong>Documenti · Linux x86_64</strong><br>1.0.0-rc.6 · Rust · GTK 4 · libadwaita</p>
</div>

<p align="center"><a href="README.md">Español</a> · <a href="README.en.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <strong>Italiano</strong> · <a href="README.pt.md">Português</a> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

Scrivi relazioni con stili, tabelle e interruzioni di pagina. Modifica i file DOCX ed esportali in PDF. È possibile creare e salvare i file offline. Sincronizzazione e servizi esterni richiedono l'accesso alla rete.

[Esempio modificabile · DOCX](showcase/it/report.docx) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.it.md) · [Guida completa (ES)](MANUAL.md) · [Installazione](#install) · [Compilazione e test](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/it/dark/docs.webp">
  <img src="showcase/it/light/docs.webp" width="100%" alt="Relazione annuale con tabella delle vendite per zona e grafico a colonne">
</picture>

## Esempio modificabile

Apri il rapporto e passa dal formato A4 a Letter e Legal. Controlla le interruzioni di pagina nelle miniature prima di salvare il PDF.

## Compatibilità · Microsoft Word

**DOCX · PDF** · DOC binario, ODT e documenti cifrati non supportati.

[DOCX](Tablas.docx) · [PDF](Tablas.pdf) · [Revision.docx](Revision.docx) · [Revision.pdf](Revision.pdf) (ES)

## Helion Core

Scegli un modello o apri un file recente. Le applicazioni condividono le impostazioni di avvio e stampa.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Scegli cosa può leggere l’assistente e controlla le proposte prima di applicarle. Il fornitore di un agente remoto può ricevere testi e file condivisi. Verifica i permessi prima di connetterti.

<a name="install"></a>

## Installazione

Queste versioni candidate sono in fase di prova privata. Lavora su copie dei tuoi file.

**AppImage** · Abilita l’esecuzione nelle proprietà del file e aprilo con un doppio clic.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.6-x86_64.flatpak
```

GNOME 51 viene installato a parte se necessario. L’isolamento può limitare agenti locali e cartelle condivise. Se hai ricevuto un archivio TAR, estrailo prima di procedere. I pacchetti locali non sono firmati.

<a name="build"></a>

## Compilazione e test

Per compilare devi avere accesso al repository dell’app e a Helion Core.

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-docs.git
cd helion-docs
cargo build --release --locked
cargo test --locked
```

[Guida completa (ES)](MANUAL.md) · [ATAJOS.md](ATAJOS.md) · [VALIDACION.md](VALIDACION.md) · [RENDIMIENTO.md](RENDIMIENTO.md) · [ROADMAP.md](ROADMAP.md)

## Repository

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.it.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.it.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.it.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.it.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.it.md) · [Helion Core](https://github.com/exo273/helion-core)

Come si comporta Helion con i tuoi file? Inizia dagli esempi. Se noti differenze, indica la versione, la distribuzione e i passaggi per riprodurle con dati fittizi.

[GitHub Issues](https://github.com/exo273/helion-docs/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-docs.svg) · [Sticker](helion-docs-sticker.svg)
