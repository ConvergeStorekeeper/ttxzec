# Telegram (optional)

Not financial advice. Futures watches are **warn-only** (no futures orders).

## Enable

Set in `.env`:

- `TELEGRAM_BOT_TOKEN`
- `TELEGRAM_CHAT_ID` (or allow-list)
- `TELEGRAM_ENABLED=1`

## Commands

`/watch`, `/price`, `/digest`, `/funding`, `/nearest`, `/buy`, `/sell`, `/top`, `/positions`, `/status`, `/time`, `/fx`, `/lang`.

## Honesty

- Alerts skip degraded (`ok=false`) and stale snapshots.
- Manual / auto trade gates still apply — [`TRADE.md`](TRADE.md).
- Status: `GET /api/telegram/status`.

More ops context: [`OPS.md`](OPS.md).


---

📡 daily picks: [https://194-242-56-10.sslip.io/m/gh](https://194-242-56-10.sslip.io/m/gh)
