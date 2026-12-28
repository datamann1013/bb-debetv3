# BBdebet v3 — Design

Visual direction, tokens and screen specs for the v3 web kiosk and admin panel.
Mockups live in `design/mockups/` and are standalone HTML files that share
`design/mockups/shared/design-system.css` on top of the local Pico.css build.

> **Revision 2 — "Steam-flat".** After review the design was flattened and
> tightened toward the actual Steam storefront/client: `#171a21` header and
> sidebar chrome, flat `#16202d` panels with 1px borders and 2px corners, no
> glows/gradients-on-cards/hover-lift, dense tables, plain-text balance,
> boxy gradient buttons, and a vendored Barlow font (`static/fonts/`).
> `shared/design-system.css` is now a one-line `@import` of the canonical
> `static/css/kiosk.css`, so app and mockups share one stylesheet.

Serve from the `v3/` directory so the relative Pico path resolves:

```sh
python3 -m http.server 8765 --directory v3
# http://localhost:8765/design/mockups/login.html
```

## Direction

Inspired by the Steam storefront: deep navy steel surfaces, dense information,
high-contrast text, sharp corners and purposeful colour accents. Biørneblæs'
identity comes from the blue brand mark with a yellow flame.

- Dark theme only (`data-theme="dark"`), flat `#1b2838` background with a
  single subtle top lightening — no radial glows.
- Kiosk: large type and touch-friendly targets (product cards, 48px+ buttons),
  calm layout for a fullscreen touch screen.
- Admin: dense tables and compact actions (14px base, `.btn-sm` in rows).
- Barlow (OFL) is vendored locally in `static/fonts/` — no external font
  requests; icons are inline SVG.

## Colour roles

The palette splits accents by meaning. Blue, green and yellow are the theme
colours; other hues appear only as category data.

| Role | Tokens | Used for |
|---|---|---|
| **Surfaces** | `--bb-bg-deep #141c26`, `--bb-bg #1b2838`, `--bb-header #171d25`, `--bb-panel #1f2d3d`, `--bb-panel-alt #24374b`, `--bb-input #16202d` | Page gradient, header/sidebar, cards, inputs |
| **Text** | `--bb-ink #fff`, `--bb-text #c6d4df`, `--bb-muted #8f98a0` | Headings, body, labels/meta |
| **Blue (interaction)** | `--bb-blue #1a9fff`, `--bb-blue-bright #66c0f4` | Links, active nav/chips, focus rings, login CTA, info badges, default stat strip |
| **Green (money / commit)** | button `#75b022 → #588a1b`, text `--bb-success #a4d007` | Primary commit buttons, prices, positive balances, "På lager", success badges, money stat strips |
| **Yellow (highlight / add)** | `--bb-yellow #ffd24a`, `--bb-yellow-deep #f2b01e` | Brand flame, favorites title/star/underline, cart count, add/create CTAs (`btn-yellow`), warnings, highlight stat strips |
| **Red (rare / danger)** | `--bb-danger #ff6b6b` | Negative balance, "Tom", avskrivning/skylder, new-semester danger button |
| **Neutral** | `--bb-panel`, borders, `--bb-muted` | Secondary buttons, disabled/tom varer, deactivated users |
| **Category palette** | `--cat-blue`, `--cat-amber`, `--cat-green`, `--cat-purple`, `--cat-pink`, `--cat-teal`, `--cat-orange`, `--cat-slate` | Only on category stripes, category badges, dots and the swatch picker |

Category hues beyond blue/yellow/green are data, not chrome: never use purple,
pink, teal or orange for buttons, navigation or status.

### Button semantics

| Class | Look | Meaning |
|---|---|---|
| `.btn-primary` | Green gradient | Commit / save / confirm ("Bekreft kjøp", "Lagre …", "Registrer føring", "Bytt passord") |
| `.btn-yellow` | Yellow gradient, dark text | Create / add ("Ny bruker", "Nytt vareinnskudd", "Opprett kategori") |
| `.btn-blue` (and login `.btn-primary`) | Blue gradient | Sign in ("Logg inn") |
| `.btn-secondary` | Dark translucent + border | Neutral actions, row actions, exports, cancel |
| `.btn-ghost` | Text only | Low-emphasis (Deaktiver, Slett) |
| `.btn-danger` | Dark red gradient | Destructive ("Start nytt semester") |
| `.btn-sm` / `.btn-lg` / `.btn-block` | Sizing modifiers | Row actions / kiosk primary / full width |

## Typography

- Stack: `"Motiva Sans", system-ui, -apple-system, "Segoe UI", Roboto, Arial, sans-serif`
- Kiosk base: 17px; login input 1.22rem; product name 1rem/750; price 1.02rem/800.
- Admin base: 15px; page title 1.6rem/850; card title .95rem/700; tables .88rem.
- Micro-labels: .66–.72rem, weight 700–800, uppercase, letter-spacing .05–.11em.
- Numeric cells and money use `font-variant-numeric: tabular-nums`.
- Norwegian money format: `15,00 kr`, negative `-55,00 kr` (from `money.rs`).

## Shape, spacing, depth

- 4px spacing grid; card padding .9–1.15rem, kiosk grid gaps 1.5rem.
- Radii: 3px buttons/inputs/chips/badges, 5–7px cards/tables/login panel.
- Shadows: subtle near-black (`--bb-shadow-sm`, `--bb-shadow`, `--bb-shadow-lg`).
- Focus: 2px solid `#66c0f4` outline with 2px offset; inputs get blue border + 3px glow.
- Background glow: blue radial at the top of the page gradient.
- Stat cards carry a 3px left accent strip: default blue, `.green`, `.yellow`, `.red`.

## Components (in `shared/design-system.css`)

- **Brand** `.brand`, `.brand-mark` (blue gradient tile with yellow flame), `.brand-text`.
- **Buttons** `.btn` + variants above; `.btn svg` for inline icons.
- **Forms** `.field` (uppercase micro-label, dark input, hint), `.form-grid`, `.form-actions`.
- **Cards** `.card`, `.card-head`, `.card-title`, `.card-body`, `.card-foot`, `.danger-card`.
- **Stats** `.stat-grid`, `.stat-card` (+ `.blue` default / `.green` / `.yellow` / `.red`),
  `.stat-label`, `.stat-value` (+ `.positive` / `.negative`), `.stat-sub`.
- **Tables** `.table-wrap` + `table.data-table`: uppercase header row, zebra rows,
  blue hover tint, right-aligned `.num`, `.muted`, `.strong`, `tfoot` sums,
  `.cell-main`, `.cell-title`, `.cell-sub`, `.avatar`, `.row-actions`.
- **Chips & badges** `.chips`/`.chip` (active blue gradient, category dot),
  `.badge` (`neutral`, `success`, `danger`, `warning`, `info`, `cat` with `--c`).
- **Callout** `.callout` (blue info) and `.callout.warn` (yellow).
- **Swatches** `.swatches`/`.swatch` (+ `.selected`) for the category colour picker.
- **Kiosk** `.kiosk-header`, `.kiosk-user`, `.balance-pill`, `.kiosk-main` (1fr + 360px
  sticky side), `.section-head`/`.section-title` (+ `.favorites` yellow treatment),
  `.product-grid`/`.product-card` (enabled, disabled/tom with diagonal hatch + `.tom-badge`),
  `.cart-card` (header with blue rule + yellow `.count-pill`, items, total row, actions),
  `.recent-card`/`.recent-list`.
- **Kiosk login** `.login-shell`, `.login-card` (blue top rule + glow), `.login-brand`,
  `.login-field`, `.login-hint`, `.login-foot`, `.autocomplete`/`.suggestions`/`.suggestion-btn`.
- **Admin** `.admin-shell` (236px sticky sidebar + main ≤ 1320px), `.sidebar`,
  `.nav-group`/`.nav-label`/`.nav-link` (active = blue bar + tinted row), `.sidebar-foot`,
  `.admin-main`, `.page-head`/`.page-title`/`.page-sub`/`.page-actions`,
  `.toolbar`, `.admin-cols` (1fr + 340/380px), `.stack`, `.count-input`, `.flow`, `.diff-*`.

## Screens (mockups in `design/mockups/`)

| File | Screen | Key points |
|---|---|---|
| `login.html` | Kiosk login | Centered panel, big username input, autocomplete list open (`ola`, `ole`), blue "Logg inn" CTA, hint about `glass`, small Admin link. |
| `purchase.html` | Kiosk purchase | Sticky header with user, auto-logout countdown, balance pill (`-55,00 kr` red). Yellow Favoritter section; product grid with category left stripes; Fanta shown disabled/hatched with `TOM` badge and price retained; cart card with items, total, green "Bekreft kjøp"; "Siste kjøp" list. |
| `admin-login.html` | Admin login | Same login shell, amber `ADMIN` badge and password field, link back to kiosk. |
| `admin-sales.html` | Salgshistorikk | Realised-price metrics (pain point #3 labels), category filter chips, search, sales table with category badges and avatar/user, totals footer, note explaining realised vs estimated. |
| `admin-storage.html` | Lager | Stat cards (varer, enheter, varelager, estimert utsalgsverdi), category chips + search, table with buy/sell/margin/stock/status, row actions Endre/+ Lot, totals footer, yellow "Nytt vareinnskudd", note about 0-count products staying visible. |
| `admin-users.html` | Brukere | User count and balance sums, filter chips (alle/aktive/deaktiverte), avatar rows, coloured balances, active/deactivated badges, row actions Juster saldo/Endre/Deaktiver, note that deactivated users are excluded from sums and never deleted. |
| `admin-categories.html` | Kategorier | Category table with colour dots and product counts, "Varer uten kategori" card, side form for new category with 8-swatch picker + hex input. Notes category filtering everywhere and fuzzy auto-suggest. |
| `admin-accounting.html` | Regnskap | Account balances (1900/1910/1400/2000), "Siste føringer" table with kind badges and account flow (`Kontanter → Varebeholdning`), side "Ny føring" form and "Kontanttelling" card with expected/diff. |
| `admin-stocktaking.html` | Varetelling | Count summary, filter chips, count table with number inputs and signed deviation/value colours, note that 0-count products are included; separate "Avviksbehandling" card classifies each deviation as Svinn/Avskrivning/Surplus. |
| `admin-settings.html` | Innstillinger | Kiosk card (glass user, rounding, auto-logout), Backup card (directory + backup now), Admin password card, red "Nytt semester" danger card describing what is kept vs archived. |

The **Eksport** nav entry has no dedicated mockup yet; exports are buttons on the
relevant pages (Salgshistorikk CSV, Regnskap XLSX) reusing the same components.
The **glass** purchase flow reuses `purchase.html` with rounded prices.

## Responsive behaviour

- `≤1100px`: admin two-column layouts collapse to one column; kiosk side narrows to 320px.
- `≤960px`: kiosk becomes single column (cart moves below products); admin sidebar
  turns into a wrapping top bar.
- `≤640px`: tighter padding, smaller product grid minimum (150px), one-column forms,
  user text hidden in kiosk header.

## Accessibility

- Text contrast: `#c6d4df` / `#8f98a0` on `#1b2838`+ panels; white headings; yellow only
  on dark surfaces; yellow buttons always use dark ink.
- Disabled/tom state is not colour-only: hatched surface + line-through + `TOM` badge.
- Focus rings visible on all interactive elements; labels are real `<label>`s.
- Kiosk targets keep ≥56px height; product cards ≥98px.
- Status badges pair colour with text (`På lager`, `Tom`, `Aktiv`, `Deaktivert`).

## Implementation mapping

- `shared/design-system.css` replaces the light-Pico overrides in `static/css/kiosk.css`
  (keep local `static/css/pico.min.css` and `static/js/htmx.min.js` for offline use;
  serve templates with `data-theme="dark"`).
- Kiosk templates: `login.html`, `purchase.html`, `partials/cart.html`,
  `partials/suggestions.html`; kiosk header/backdrop become shared partials.
- Admin templates: add an admin layout partial with the sidebar (active link per page),
  then pages for salgshistorikk, lager, brukere, kategorier, regnskap, varetelling,
  innstillinger matching the mockups (Phases 2–6).
- Keep htmx targets/flow unchanged (`POST /cart/add` swaps `#cart`, autocomplete swaps
  `#suggestions`). Inline SVG icons and the flame mark are copied into templates.
- Dates/amounts come from the kernel (`money.rs`), not hardcoded as in mockups.

## Not covered / decisions

- No light theme toggle — dark only, matching the chosen direction.
- No dedicated Eksport page mockup (see above).
- Real templates and CSS have **not** been updated to this design yet; mockups are the
  approval artifact before mapping into `v3/static/` and `v3/templates/`.
