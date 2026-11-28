# BBdebet v3 — Logikk

Behavioral spesifikasjon. Implementasjon refererer dette dokumentet.

## Entiteter

| Entitet | Felt | Notater |
|---|---|---|
| **User** | id, username, email, balance, active, created_at | `active=false` = deaktivert, ikke slettet (salg refererer) |
| **Product** | id, name, category_id, pant, archived | `archived=true` = skjult fra kiosk, beholdes i historikk |
| **InventoryLot** | id, product_id, buy_price, sell_price, count, created_at | Per-lot prising. FIFO-dekrementering etter `created_at` |
| **Sale** | id, timestamp, user_id, product_id, lot_id, price_paid, earnings, category_id_at_sale | Kategori snapshottes ved salgstidspunkt |
| **Transaction** | id, timestamp, kind, from_user_id, to_user_id, amount | kind ∈ {purchase, deposit, transfer, adjustment} |
| **LedgerEntry** | id, timestamp, from_account, to_account, amount, kind, comment | kind ∈ {utlegg, innskudd, vareinnskudd, svinn, avskrivning, kontanttelling, øreavrunding} |
| **Loss** | id, timestamp, product_id, quantity, value, kind | kind ∈ {svinn, avskrivning, surplus} |
| **CashCount** | id, timestamp, counted, expected, diff | |
| **Category** | id, name, color | color som hex-streng |
| **Settings** | key, value | glass-user config, auto-logout, backup-mappe, etc |

## Konti (accounts)

Standardkontoer ved initialisering (samme som v2):

| Navn | Nummer | Type |
|---|---|---|
| Varebeholdning | 1400 | balanse |
| Pant | 1410 | balanse, ikke-kontant |
| Kontanter | 1900 | balanse, kontant |
| Bankkonto | 1910 | balanse, kontant |
| Debetbok | 2000 | balanse, ikke-kontant |
| Avanse | 3000 | resultat |
| Sponsing | 7000 | balanse, ikke-kontant |
| Gaver | 7010 | balanse, ikke-kontant |
| Rekvisita | 7020 | resultat |
| Svinn | 8000 | resultat |
| Avskrivning | 8010 | resultat |
| Øreavrunding | 8020 | resultat |

## Flow 1 — Innlogging (kiosk)

1. Skjerm viser brukernavn-input med autocomplete.
2. Bruker **taster** navn (ikke velger fra dropdown). Autocomplete foreslår matcher.
3. Submit.
4. Bruker eksisterer og er aktiv → innlogget, ser kjøpsskjerm.
5. Bruker eksisterer ikke → feilmelding "Finner ikke bruker".
6. Glass user (spesialnavn, default "glass") → anonym kontantmodus, priser avrundes opp til nærmeste N kr.
7. Auto-utlogging etter X minutter inaktivitet (konfigurerbar, v2 default 5 min).

## Flow 2 — Kjøp (kiosk)

Dette er kjernen i appen.

1. Innlogget bruker ser: favoritter (mest kjøpte) + alle varer på lager som knapper.
2. Klikk vare → lagt i handlekurv. Kurv viser varer + løpende total.
3. Klikk vare igjen → antall øker.
4. **0-count varer**: vises som deaktivert "tom"-knapp, ikke fjernet fra visning. Gjør det enkelt å redigere en batch hvis den feilaktig ble tømt. *(Pain point #6)*
5. Bekreft kjøp → for hver vare i kurven:
   - Dekrementer inventory lot med **FIFO** (eldste lot først, etter `created_at`). Når lot er tom, gå til neste.
   - Debiter brukers saldo (kan gå negativt — det er en debetbok).
   - Logg salg med `category_id_at_sale` snapshot.
   - Logg transaksjon (kind=purchase).
6. Saldo kan gå negativt uten grense. *(Beslutning B)*
7. Ved avslutning/krasj uten bekreftet kjøp: varer i kurv returneres til inventory. *(Beslutning C — v2 behavior)*
8. Glass user: hver vares pris avrundes opp til nærmeste N kr, salg logges uten user_id.

## Flow 3 — Admin: Lager

1. **Legg til vare** (navn, innkjøpspris, salgspris, pant, kategori, antall).
2. **Rediger vare** (endre navn, pris — påvirker fremtidige lot, ikke historiske salg).
3. **Legg til inventory lot** (eksisterende vare, ulik innkjøps/salgspris, antall).
4. **Varetelling** (stocktaking):
   - List alle ikke-arkiverte varer (inkludert 0-count).
   - Admin taster opptelt antall per vare.
   - System beregner avvik (opptelt − forventet).
   - Avvik vises i egen **Avvik**-visning.
5. **Avviksbehandling** (separate flow):
   - For hvert avvik klassifiserer admin som: **svinn** (tap), **surplus** (overskudd), eller **avskrivning** (depreciation).
   - Hver klassifisering oppretter `Loss`-entry + `LedgerEntry`.
   - Dette er separert fra varetellingen selv. *(Pain points #4, #5)*

## Flow 4 — Admin: Brukere

1. **Legg til bruker** (brukernavn, email).
2. **Rediger bruker** (endre navn, email, saldojustering med årsak).
3. **Deaktiver bruker** (ikke slett — salgshistorikk refererer).

## Flow 5 — Admin: Regnskap

1. **Utlegg** (utgift betalt av noen, refundert fra konto).
2. **Innskudd** (kontant → bank).
3. **Vareinnskudd** (varer kjøpt for kiosken, lager øker, kontant synker).
4. **Kontanttelling**: tast opptelt beløp, system viser forventet, diff → ledger.
5. **Svinn** som egen inngang: admin registrerer svinn direkte (ikke via varetelling), velger vare + antall, verdi = buy_price × qty.
6. **Avskritning** som egen inngang: samme UI som svinn, ulik kind. *(Pain point #4)*
7. **Eksport**: XLSX ved semesterslutt (ledger entries + cash counts + summary).

## Flow 6 — Admin: Kategorier

1. CRUD kategorier (navn, farge).
2. Tildel vare → kategori.
3. Fuzzy auto-forslag ved ny vare.
4. **Kategorier overalt**: alle lister/tabeller i admin støtter filtrering og sortering på kategori — lagervisning, salgshistorikk, tap, etc. *(Pain point #8 — admin vil ha kategorier for sortering og lesbarhet, ikke seed-data)*

## Flow 7 — Eksport

1. **Salgshistorikk CSV** — kolonner: timestamp, user, product, category, price, earnings. *(Pain point #7)*
2. **Lagerstatus CSV** — product, buy_price, sell_price, count, pant, category.
3. **Tap CSV** — timestamp, product, quantity, value, kind.
4. **Regnskap XLSX** — ledger entries + cash counts + summary.

CSV-formatene matcher v2, slik at eksisterende script/Excel-tooling fortsetter å fungere.

## Flow 8 — Nytt semester

1. Arkiver nåværende data (salg, transaksjoner, ledger, tap, kontanttellinger) til timestampede tabeller/filer.
2. **Hva resettes?** Brukere+saldo beholdes, lager beholdes, salgshistorikk arkiveres. *(Beslutning D — v2 behavior)*

## Flow 9 — Backup

1. Periodisk backup av SQLite-database til konfigurerbar mappe.
2. Mappe set i installer/settings — kan være separat disk eller remote share.
3. Erstatter v2's "autosend to remote (UiO-backup)".

## Beslutninger (endelige)

| # | Beslutning | Verdi |
|---|---|---|
| A | Inventory-dekrementering ved salg | **FIFO** (eldste lot først, etter `created_at`) |
| B | Negativ saldo-grense | **Ubegrenset** (debetbok, negativ = skylder penger) |
| C | Handlekurv ved avslutning/krasj | **Returneres til inventory** hvis ikke bekreftet kjøp |
| D | Nytt semester reset | **Behold brukere+saldo+lager, arkiver salgshistorikk** |
| E | Admin-autentisering | **Ett passord i settings** (ingen admin-brukerkontoer) |
| F | 0-count varer i kioskvisning | **Deaktivert "tom"-knapp**, lett å redigere batch ved feil |
| G | Kvittering etter kjøp | **Ingen** — bare saldo-oppdatering på skjerm |

## Smertepunkter → løsning

| # | Smertepunkt | Løsning i v3 |
|---|---|---|
| 1 | Initiell meny-popup borte | htmx server-renderet autocomplete, ingen JavaFX-event-ordensproblemer |
| 2 | Popups ikke pålitelige | Server-renderet validering, ingen klient-sidet dialog-state |
| 3 | "Total salgspris" forvirrende | To rene spørringer: realisert vs anslått. Tydelige labels |
| 4 | Kun svinn, ingen avskritninger | `losses.kind`-kolonne + `LedgerEntry`-konto for avskritning |
| 5 | Svinn som egen greie | Separate admin-ruter for svinn/avskritning/surplus |
| 6 | Vareopptelling mister 0-varer | `products`-rad persisterer ved count 0. Varetelling lister alle |
| 7 | Kategorier i CSV salgshistorikk | `sales.category_id_at_sale` snapshot + JOIN ved eksport |
| 8 | Generelt kategori for cola etc | Kategorier overalt — filtrering/sortering i alle admin-lister |
