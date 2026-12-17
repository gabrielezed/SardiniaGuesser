<p align="center">
  <a href="https://gabrielezed.github.io/SardiniaGuesser/"><img src="branding/feature.png" width="420" alt="SardiniaGuesser"></a>
</p>

<h1 align="center">Can you find all 377 municipalities of Sardinia?</h1>

<p align="center">
  <strong><a href="https://gabrielezed.github.io/SardiniaGuesser/">Play in your browser · Gioca ora</a></strong><br>
  Italian and English · No installation or account required
</p>

SardiniaGuesser is a map quiz about Sardinia. Read a place name, zoom in and tap where you think it belongs. If you miss, the map shows you the right answer. At the end of the round, you can practise just the places you missed.

**Try a first round.** Choose **Historical** (*Storica*) and select **Romangia**. Can you tell Sennori and Sorso apart by their outlines? Once you know the area, try **Borders** to see how the neighbouring towns fit together.

<p align="center">
  <img src="branding/screens/phone-study-en.png" width="30%" alt="Study mode with the searchable atlas">
  <img src="branding/screens/phone-practice-en.png" width="30%" alt="Practising on the map">
  <img src="branding/screens/phone-mastery-en.png" width="30%" alt="Mastery map showing progress across Sardinia">
</p>

## Play offline

Download [Windows x64 (ZIP)](https://github.com/gabrielezed/SardiniaGuesser/releases/download/v1.0.0-rc.2/SardiniaGuesser-1.0.0-rc.2-windows-x64.zip) or [Linux x86_64 (AppImage)](https://github.com/gabrielezed/SardiniaGuesser/releases/download/v1.0.0-rc.2/SardiniaGuesser-1.0.0-rc.2-x86_64.AppImage). See the [release notes](https://github.com/gabrielezed/SardiniaGuesser/releases/tag/v1.0.0-rc.2) for requirements, launch instructions and checksums.

## Four quizzes and a study atlas

| Mode | What you do |
| --- | --- |
| **Historical** · Storica | Pick one or more historical subregions and find the municipalities within them. |
| **Administrative** · Istituzionale | Find municipalities grouped by today's administrative boundaries. |
| **Subregions** · Subregioni | Locate the historical regions themselves, from Gallura to Sulcis. |
| **Borders** · Confini | Start with one municipality and find each neighbour by name. |
| **Study** · Studio | Search the atlas, explore borders and start a quiz in the area you're viewing. Take your time here. There's no clock or score. |

## See what sticks

Each correct first guess earns **100 points** and extends your streak. Finish a round to save your results. The mastery map shows which places need another look and which you've recognised in at least three different sessions. Review rounds count towards mastery and leave your personal bests intact.

Progress stays in your browser or on your device. Before clearing site data or switching devices, export a backup from **Settings**. You can restore it on another device or replay the tutorial from the same menu.

[Privacy policy](https://gabrielezed.github.io/SardiniaGuesser/privacy.html) · [More screenshots](branding/screens)

## About the map

Municipal boundaries come from [ISTAT's 1 January 2026 dataset](data/README.md). Historical regions have less clear-cut borders. For the quiz, each municipality belongs to one primary subregion. The [historical geography notes](docs/specifications/historical-geography.md) explain the choices and document disputed cases.

## Built with

Rust handles the quiz rules and scoring. Dioxus renders the interface and interactive SVG maps on the web via WebAssembly, and on Windows and Android via native WebViews. The native builds include the atlas for offline play.

[Build and test locally](docs/development.md) · [Packaging](docs/release.md) · [Map data and licensing](data/README.md)

The source code has no license yet.
