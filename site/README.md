# Siamscape website

The game's public website, built with TanStack Start. `../web/preview.sh` installs it and `../web/serve.mjs` runs it behind the game gateway on the same origin, so `/api/*` and `/game` work from every page.

- `src/routes/` — Home, sign in, account, play (the game in a full-window frame with fullscreen) and hiscores.
- `src/lib/api.ts` — Calls to the account API through the gateway.
- `src/lib/session.tsx` — The signed-in account, shared by every page.
- `src/styles.css` — The game's dusk palette.

Run it on its own with `npm run dev` only for layout work. Account calls need the gateway.
