# Design System — Monochrome Glass

Implemented in Block 2. Tokens: `assets/themes/tokens.css`. Components: `src/ui/`. Layout and views: `src/app/`.

## Hard rule

Allowed: `#000000`, `#FFFFFF`, transparent versions, opacity variants, black-white gradients, blur, shadows. Forbidden: every hue and every grey hex. No coloured icons, no coloured status. User PDF content is shown as-is. Enforced by `python scripts/check_monochrome.py` (CSS, TypeScript, HTML, SVG assets) and by unit tests.

## Themes

`data-theme` on the root element selects `dark` or `light`. With no attribute the stylesheet follows the operating system through `prefers-color-scheme`. The preference (`system`, `dark`, `light`) is stored in SQLite (`settings.theme`) and applied by `src/ui/theme/theme.ts`. `system` removes the attribute, so a Windows theme change takes effect without a restart.

| Token | Dark | Light |
|---|---|---|
| `--base` | `#000000` | `#FFFFFF` |
| `--ink` | `#FFFFFF` | `#000000` |
| `--text-1` | white 96% | black 94% |
| `--text-2` | white 64% | black 62% |
| `--text-3` | white 40% | black 46% |
| `--glass-1/2/3` | white 5%, 9%, 14% | black 3.5%, 6%, 10% |
| `--border-1/2` | white 10%, 20% | black 9%, 18% |
| `--edge` (top highlight) | white 12% | white 90% |
| `--sheen` | white 8% to 0 gradient | white 70% to 0 gradient |
| `--scrim` | black 62% | white 66% |

Scale: radius 8, 12, 18, 26 px. Spacing 4 px base. Motion 120 ms (hover), 220 ms (panels), `cubic-bezier(0.2, 0.8, 0.2, 1)`.

## Contrast rules, tested

`tests/frontend/tokensContrast.test.ts` computes real contrast ratios from the token file in all three theme blocks.

| Token | Required ratio against `--base` |
|---|---|
| `--text-1` | 7:1 |
| `--text-2` | 4.5:1 |
| `--text-3` (hints, disabled) | 3:1 |
| `--border-2` | 1.2:1 |

The first light-theme draft had `--text-3` at 38%, which fails 3:1. It was raised to 46% to satisfy the rule. The test was verified to fail when a token is weakened.

## Typography

Geist Sans, bundled in `assets/fonts/geist-sans/`, weights 400, 600, 700. Wordmark and titles use tight tracking (`-0.03em`). Sentence case everywhere. Sizes: 13 caption, 14 controls, 15 body, 18 headings, 34 page title, 44 hero.

## Glass without colour

Panels are `.glass`: a translucent fill, a top-edge highlight (`--edge`), a soft `--sheen` gradient, a 1 px border and a shadow over a backdrop blur. The window background is pure black or white with two soft radial halos. OS-level Mica and Acrylic are not used (ADR-005).

**Lesson learned from visual review:** a `.glass` panel creates its own stacking context, so its children cannot paint above later sibling panels. Anything that pops out of a panel (dropdown lists, dialogs) is rendered in a portal on `document.body` and given an opaque `--base` layer under its glass fill, otherwise page text shows through. The sidebar has a higher stacking level so its tooltips are not covered by the content.

## Status without colour

| State | Treatment |
|---|---|
| Success | inverted pill with check icon and text |
| Error | heavy 2 px outline pill with warning-triangle icon and text |
| Warning | dashed outline pill with alert icon and text |
| Busy | pulsing dot with text, or animated progress |
| Neutral | quiet outline pill |
| Disabled | 40% opacity, no hover response |
| Selected | inverted fill (`--ink` background, `--base` text) |

## Components (all in `src/ui/`)

| Component | Notes |
|---|---|
| `Button`, `IconButton` | primary (inverted), secondary (glass), ghost; busy state disables and sets `aria-busy`; icon buttons require a label |
| `GlassPanel` | glass surface at two levels |
| `SegmentedControl` | radio-group semantics, roving tab stop, arrow, Home and End keys |
| `Toggle` | `role="switch"` |
| `Dropdown` | combobox and listbox, keyboard operable, list in a portal, closes on outside click, scroll, resize |
| `Dialog` | modal, labelled, focus moves in, Tab is trapped, Escape and scrim close, focus returns to the opener |
| `Tooltip` | describes its trigger through `aria-describedby`, shows on hover and focus, Escape dismisses |
| `ProgressBar`, `ProgressRing` | determinate and indeterminate, correct ARIA values, values clamped |
| `Skeleton` | shimmer, hidden from assistive technology |
| `EmptyState` | icon, title, description, action |
| `StatusBadge` | see above |
| `Icon` | 19 outline icons, 1.75 px stroke, `currentColor` only |

Deferred until a block needs them (no speculative code): toast notifications, slider, context menu.

## Layout

Sidebar and main area. The sidebar shows labels at 232 px and icons only at 76 px. It collapses automatically below 1100 px window width and can be collapsed by the user (stored in `settings.sidebar_collapsed`). The top bar holds the document tabs and a theme cycle button. The tool grid uses `auto-fit` columns, so four cards stay on one row at the minimum window width. Minimum window size is 960 x 600.

## Motion and accessibility

Only opacity and transform are animated. `prefers-reduced-motion` disables transitions and animations. Visible focus ring on every interactive element (2 px `--ink` outline). Icon-only controls have accessible names. Meaning never depends on colour.

## Visual verification

Reference screenshots in `docs/screenshots/` were rendered by Firefox 159.0 headless against the production build with a mocked backend, at 1280 and 1000 px widths, in both themes. **They are not WebView2 renders.** Backdrop blur, font smoothing and scaling must be reviewed on Windows (`docs/WINDOWS_TEST_CHECKLIST.md`).
