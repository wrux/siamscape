# Siamscape brand

Siamscape is an old-school adventure on the rivers of Siam. The brand is dusk on the water: the hour the lanterns are lit, the market is busiest and the temples turn to silhouettes. It should feel warm, handmade and a little ceremonial, never neon or corporate.

The website (`site/`) is the reference implementation. Tokens live at the top of `site/src/styles.css` and the mark, lockup, weave and journey steps in `site/src/components/Brand.tsx`.

## Name

- **Siamscape**, one word, capital S only. Set in capitals in the wordmark.
- Thai: **สยามสเคป**. It accompanies the wordmark as a second line and never replaces it.
- Tagline: *An old-school adventure on the rivers of Siam.*

## Mark

A lotus bud that is also a temple spire, lit above its own reflection on the river, inside a redented lozenge. The stepped shoulders come from *yo mum*, the redented corners of a chedi.

- One colour, always. Gilt on dark, or night on gilt. No gradients inside the mark.
- Source: `Mark` in `Brand.tsx`, `site/public/mark.svg` (favicon) and the loading screen in `web/index.html`.
- Keep clear space of one reflection line (about a sixth of the mark) on every side. Smallest size is 20 px.

## Colour

| Token | Hex | Use |
| --- | --- | --- |
| `--ink` | `#0d0f1f` | Footer, game bar, deepest ground |
| `--night` | `#14172b` | Page ground |
| `--dusk` | `#231b34` | Raised bands |
| `--plum` | `#33202f` | Panels |
| `--gilt` | `#e6b866` | The mark, rules, labels, links |
| `--gilt-bright` | `#ffdc91` | Headings, figures |
| `--lantern` | `#ff9d40` | Glow only |
| `--lacquer` | `#c4472b` | The one primary action, the active tab |
| `--jade` | `#7fcbb0` | Success, "you", completed steps |
| `--paper` | `#fff0c7` | Body text |
| `--sand` | `#d8c6ad` | Secondary text |

Lacquer is rationed: one lacquer button per view. Jade never competes with it.

## Type

- **Chonburi** for the wordmark, headings and figures. It has matching Thai and Latin letters, so สยามสเคป and SIAMSCAPE sit together.
- **Sarabun** for everything else. Labels and buttons are Sarabun 600 in tracked capitals.
- Both are open-licensed and self-hosted through Fontsource. The game client keeps Georgia until it ships the same fonts.

## Shapes and motifs

- **Redented corners.** Panels and buttons step in at each corner (`--redent`). No rounded corners anywhere.
- **Gold leaf.** Ranks sit on a small square turned 45°. First place is solid leaf.
- **The weave.** A band of small lozenges (`Weave`), after the hem of a pha sin, divides sections.
- **The dusk landscape.** `Landscape.tsx` is the hero and sign-in art, shared with the game's loading screen.

## Voice

Plain and warm. Say what the player does next: "Name your character", "Enter the world", "Continue playing". Use the world's own places and things (the pier, Chatuchak Market, the Lotus Chest) rather than generic fantasy. A single Thai word as a greeting is welcome (สวัสดี). Don't sprinkle Thai for decoration.
