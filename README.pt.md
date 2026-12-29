<div align="center">
  <img src="helion-docs.svg" width="80" alt="">
  <h1>Helion Docs</h1>
  <p><strong>Documentos · Linux x86_64</strong><br>1.0.0-rc.6 · Rust · GTK 4 · libadwaita</p>
</div>

<p align="center"><a href="README.md">Español</a> · <a href="README.en.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <strong>Português</strong> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

Escreve relatórios com estilos, tabelas e quebras de página. Edita ficheiros DOCX e exporta-os para PDF. Você pode criar e salvar arquivos offline. Sincronização e serviços externos requerem acesso à rede.

[Exemplo editável · DOCX](showcase/pt/report.docx) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.pt.md) · [Guia completo (ES)](MANUAL.md) · [Instalação](#install) · [Compilação e testes](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/pt/dark/docs.webp">
  <img src="showcase/pt/light/docs.webp" width="100%" alt="Relatório anual com vendas por zona e gráfico de colunas">
</picture>

## Exemplo editável

Abre o relatório e alterna entre A4, Carta e Legal. Confirma as quebras de página nas miniaturas antes de guardar o PDF.

## Compatibilidade · Microsoft Word

**DOCX · PDF** · Sem DOC binário, ODT ou documentos criptografados.

[DOCX](Tablas.docx) · [PDF](Tablas.pdf) · [Revision.docx](Revision.docx) · [Revision.pdf](Revision.pdf) (ES)

## Helion Core

Escolha um modelo ou abra um arquivo recente. As aplicações compartilham as configurações de inicialização e impressão.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Escolhe o que o assistente pode ler e revê as sugestões antes de as aplicar. O provedor remoto pode receber textos e arquivos compartilhados. Confira as permissões antes de conectar.

<a name="install"></a>

## Instalação

Estas versões candidatas estão em testes privados. Trabalha com cópias dos teus ficheiros.

**AppImage** · Permite a execução nas propriedades do ficheiro e abre-o com um duplo clique.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.6-x86_64.flatpak
```

O GNOME 51 é instalado à parte se necessário. O isolamento pode limitar agentes locais e pastas compartilhadas. Se recebeste um arquivo TAR, extrai primeiro o conteúdo. Os pacotes locais não estão assinados.

<a name="build"></a>

## Compilação e testes

Para compilar, precisas de acesso ao repositório da aplicação e ao Helion Core.

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-docs.git
cd helion-docs
cargo build --release --locked
cargo test --locked
```

[Guia completo (ES)](MANUAL.md) · [ATAJOS.md](ATAJOS.md) · [VALIDACION.md](VALIDACION.md) · [RENDIMIENTO.md](RENDIMIENTO.md) · [ROADMAP.md](ROADMAP.md)

## Repositórios

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.pt.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.pt.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.pt.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.pt.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.pt.md) · [Helion Core](https://github.com/exo273/helion-core)

Como funciona o Helion com os teus ficheiros? Começa pelos exemplos. Se encontrares diferenças, indica a versão, a distribuição e os passos para as reproduzir com dados fictícios.

[GitHub Issues](https://github.com/exo273/helion-docs/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-docs.svg) · [Sticker](helion-docs-sticker.svg)
