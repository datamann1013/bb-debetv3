# BBdebet v3

Ny versjon av BBdebet, omskrevet fra v2 (Java/JavaFX). Se `../legacy/` for
forrige versjon.

## Status

**Planlegging.** Implementasjon ikke startet.

## Hva er BBdebet?

Digital debetbok for Biørneblæs' selvbetjente snacks- og kaffehjørne. Brukere
logger inn med navn, kjøper varer, og saldo føres automatisk. Administratoren
fører lager, vareinnskudd, utlegg og kontantbeholdning, og kan eksportere
regnskap ved semesterslutt.

## Hvorfor v3?

v2 (2019–2021) er skrevet i Java med JavaFX, med 9 handskrevne CSV-filer som
lagring.

Smertepunkter fra brukerne, og hvordan v3 løser dem ved roten:

1. **Initiell meny-popup forsvunnet** — htmx server-renderet autocomplete, ingen
   JavaFX-event-ordensproblemer.
2. **Popups ikke pålitelige** — server-renderet validering, ingen klient-sidet
   dialog-state.
3. **"Total salgspris" forvirrende** — to rene spørringer: realisert
   (`SUM(price_paid) FROM sales`) vs anslått (`SUM(count * sell_price) FROM
   products`). Tydelige labels.
4. **Kun svinn, ingen avskritninger** — `losses.kind`-kolonne
   (`svinn`/`avskrivning`/`surplus`) + tilhørende konto.
5. **Svinn som egen funksjon** — separate admin-ruter for svinn og avskrivning,
   ikke blandet inn i varetelling.
6. **Vareopptelling mister 0-varer** — `products`-raden persistenter ved count 0.
   Varetelling lister alle ikke-arkiverte varer.
7. **Kategori i salgshistorikk** — `sales.category_id_at_sale` (snapshot) +
   JOIN ved eksport.
8. **Generelle kategorier** — seed-data med vanlige produkter forhåndskartlagt
   (cola, snacks, kaffe, etc).

## Arkitektur

| Lag            | Valg                                                              |
|----------------|-------------------------------------------------------------------|
| Språk          | Rust                                                              |
| Web-rammeverk  | axum                                                              |
| Templating     | askama (server-rendered HTML)                                     |
| Interaktivitet | htmx (ingen SPA, ingen React)                                     |
| Database       | SQLite                                                            |
| SQL            | rusqlite (synkron, enkel)                                         |
| Penger         | rust_decimal (ikke f64 — v2 brukte double, latent avrundingsbug)  |
| Fuzzy search   | strsim / rapidfuzz-rs                                             |
| Deployment     | Én binær + én SQLite-fil                                          |

Kjøres som én prosess på kiosken, tilgjengelig via nettleser i fullscreen.

## Hva tas med fra v2

- Domeinmodell: `Product`, `Sale`, `User`, `Storage`, `Ledger`, `Account`,
  `Losses`.
- `TransactionHandler`-regler (flytt vare, debiter bruker, krediter avanse,
  logg salg).
- `Ledger`/`Account`/`Expense`-struktur for regnskap.
- CLI-kommandonavn fra `Kernel.parseAndRunCommand` (`addUser`, `newSale`,
  `getBalance`, ...) som administrasjons-CLI for batch-operasjoner.
- **Glass user**: anonym kontantmodus med prisavrunding (keepes).
- **Per-lot prising**: samme vare kan ha ulik innkjøps/salgspris samtidig
  (keepes via `inventory_lots`-tabell).

## Hva droppes fra v2

- EULA-bekreftelse.
- Plugins-system (`PluginFactory`, 205 LOC).
- Epostsending (`EmailSender`, `TextTemplate`).
- Autosend til ekstern server (UiO-backup).
- JavaFX GUI.
- CSV som primærlagring (erstattes av SQLite; CSV-eksport beholdes).

## Regnskap (basic, per v2-roadmap)

- Track utlegg, innskudd, vareinnskudd.
- Kontantbeholdning (tell opp ved semesterstart/slutt).
- Eksporter regnskap som regneark ved semesterslutt.
- Ingen dobbel bokføring, ingen balansespekke.

## Eksport

- Salgshistorikk som CSV (med kategori-kolonne).
- Lagerstatus som CSV.
- Tap/svinn som CSV.
- Regnskap som regneark (XLSX) ved semesterslutt.

CSV-formatene matcher v2 sine, slik at eksisterende script og Excel-tooling
fortsetter å fungere.

## Migrering

Engangsmigrering ved cutover: les v2's 9 filer fra `~/.bbdebet2/`, skriv til
SQLite. Alle formater er CSV (inkl. `users.usl` som er CSV til tross for
filendelse). Originale filer arkiveres.

| v2-fil                        | v3-tabell                       |
|-------------------------------|---------------------------------|
| `users.usl` + `inactive.usl`  | `users` (med `active`-flagg)    |
| `storage.csv`                 | `products` + `inventory_lots`   |
| `categories.csv`              | `categories` + mapping          |
| `saleshistory.csv`            | `sales` (med kategori-snapshot) |
| `transactionhistory.csv`      | `transactions`                  |
| `ledger.csv` + `accounts.csv` | `ledger_entries` + `accounts`   |
| `losses.csv`                  | `losses` (med `kind`-kolonne)   |
| `settings.properties`         | `settings`                      |