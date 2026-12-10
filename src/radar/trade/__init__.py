# 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
"""Manual KuCoin trading — never auto-executed from the scanner."""

from .kucoin_manual import KuCoinManualTrader, TradeRequest, TradeResult

__all__ = ["KuCoinManualTrader", "TradeRequest", "TradeResult"]
