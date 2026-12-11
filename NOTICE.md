# Credits

`dioxus-cell-info` is an independent re-implementation in Rust and Kotlin. Its
data model, JSON key names and public concepts follow these Flutter plugins,
both released under the BSD 2-Clause licence; **no source code was copied**:

- [`sumanrajpathak/flutter_cell_info`](https://github.com/sumanrajpathak/flutter_cell_info)
- [`eslamfaisal/FlutterCellInfo`](https://github.com/eslamfaisal/FlutterCellInfo)

The plugin architecture (`#[manganis::ffi]`, Gradle module, class loaded through
the Activity's class loader) was learned from the public Dioxus plugin crates
`dioxus-blec` and `g3-native-plugins`.
