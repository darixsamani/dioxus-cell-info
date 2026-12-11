# Changelog

## 0.1.0

- First release: Dioxus 0.7 port of `flutter_cell_info`.
- GSM, WCDMA, LTE, NR, CDMA and TD-SCDMA cells (serving, secondary, neighbours).
- Band / frequency resolution in Rust (EARFCN, NR-ARFCN, UARFCN, ARFCN).
- SIM list, service state (network type, 5G NSA state, carrier aggregation), GPS, device info.
- `use_cell_info` hook, `mock` feature for desktop development.
- `examples/drive-test`: drive-test app (live view, GPS route, stats, CSV export).
