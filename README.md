> 🚀 **free trading signals — daily picks** — [start here](https://194-242-56-10.sslip.io/m/gh)

<p align="center">
  <a href="https://github.com/Gruver87">
    <img src="https://raw.githubusercontent.com/Gruver87/Gruver87/main/assets/card-dup-market-radar.png" alt="dup-market-radar — Spot Market Cockpit & Mobile PWA" width="880" />
  </a>
</p>

# DUP Market Radar

**English** · [Русский](README.ru.md)

**Crypto market watchlist and alerts: spot, futures (watch only), memes, stables, listings, large prints. Runs locally on Windows · Linux · macOS.**

**Version:** 0.2.116 · [DUP Labs](https://github.com/Gruver87) · Uladzimir Dabranski

[![ci](https://github.com/Gruver87/dup-market-radar/actions/workflows/ci.yml/badge.svg)](https://github.com/Gruver87/dup-market-radar/actions/workflows/ci.yml)
[![release](https://img.shields.io/github/v/release/Gruver87/dup-market-radar?display_name=tag)](https://github.com/Gruver87/dup-market-radar/releases)

> Not financial advice. Not a broker. Full text: [`docs/DISCLAIMER.md`](docs/DISCLAIMER.md).

## What it does

- **Watchlist** — spot, futures (watch-only), memes, stables, listings, whales (size proxy).
- **MTF** — 15m / 1h / 4h short windows for a sampled top-N.
- **Digests** — 1h movers, funding extremes, listings, status.
- **Alerts** — price, ±%, funding/OI watch.
- **Dashboard** — localhost web panel ([`docs/CONSOLE.md`](docs/CONSOLE.md)).
- **Telegram** — bot (`/watch`, `/price`, `/digest`, `/funding`, …) — [`docs/TELEGRAM.md`](docs/TELEGRAM.md).
- **PWA** — phone panel that connects to the host — [`docs/PWA.md`](docs/PWA.md).

| Russian | English |
|---------|---------|
| ![console RU](docs/console/console-ru.png) | ![console EN](docs/console/console-en.png) |

## What it doesn't do

- It doesn't provide signals or profit predictions.
- It does not give financial advice.
- It doesn't trade automatically unless you explicitly enable opt-in auto-trade (default **OFF**; needs keys + `dry_run=false`; kill-switch).
- **No futures trading** — futures are watch-only; futures auto **never**.

## Install

```powershell
cd dup-market-radar
python -m venv .venv
.\.venv\Scripts\Activate.ps1
pip install -r requirements.txt
.\scripts\build_native.ps1   # optional; better for a prod-like score
copy .env.example .env       # keys only if you trade
.\scripts\run_radar.ps1
```

Open [http://127.0.0.1:8787/](http://127.0.0.1:8787/).

Docker (python-lab, no native wheel):

```powershell
docker compose up --build
```

New here: [`docs/START_HERE.md`](docs/START_HERE.md).

## Quick start

```powershell
.\scripts\run_radar.ps1
# → http://127.0.0.1:8787/  Watchlist · Markets · Ops · Help
```

## Key CLI commands

| Command | What it does |
|---------|------------|
| `.\scripts\run_radar.ps1` | Start Radar |
| `.\scripts\ops_board.ps1` | Status board |
| `.\scripts\go_ready.ps1` | Ops-ready checklist |
| `.\scripts\verify.ps1 -Profile Quick` | Quick check |
| `.\scripts\verify.ps1 -Profile Full` | Full check |

Other profiles and scripts: [`docs/ADVANCED_CLI.md`](docs/ADVANCED_CLI.md).

## What Radar doesn't catch

- Profit guarantees, “alpha”, or “buy tomorrow” signals.
- The full universe on every exchange (MTF = sampled top-N / ensure_cap).
- Futures auto-trading (forbidden by policy).
- A 48h soak without a pack on disk (`approx_48h_claim_ok`).

More: [`docs/LIMITS.md`](docs/LIMITS.md).

## Documentation

- [`docs/START_HERE.md`](docs/START_HERE.md) — quick start
- [`docs/CONSOLE.md`](docs/CONSOLE.md) / [`docs/DASHBOARD.md`](docs/DASHBOARD.md) — panel
- [`docs/TELEGRAM.md`](docs/TELEGRAM.md) · [`docs/PWA.md`](docs/PWA.md)
- [`docs/OPS.md`](docs/OPS.md) · [`docs/CONFIG.md`](docs/CONFIG.md)
- [`docs/LIMITS.md`](docs/LIMITS.md) · [`docs/DISCLAIMER.md`](docs/DISCLAIMER.md)
- [`docs/TRADE.md`](docs/TRADE.md) · [`docs/LIVE_MONEY.md`](docs/LIVE_MONEY.md)
- Index: [`docs/README.md`](docs/README.md)

## License

MIT — [`LICENSE`](LICENSE). Using this software means you accept [`docs/DISCLAIMER.md`](docs/DISCLAIMER.md).


---

### 📡 Follow

free trading signals — daily picks → https://194-242-56-10.sslip.io/m/gh
