## v0.11.0

### Features

* Define reusable styles with `header := [[text=bold]]`. Apply them to a cell with `[[#header]]` or a row with `![[#header]]`.
* Use four- or eight-digit hex colors with an alpha channel. Excel and Google Sheets receive solid colors blended against the cell background.
* Protect cells and rows with `[[lock]]` and `![[lock]]` in Excel and Google Sheets. Excel protection is passwordless. CSV output is unchanged.

### Fixes

* Excel notes now include the drawing coordinates needed to open the workbook without a repair prompt.
* Excel now honors border colors.

### Compatibility

* Rust callers constructing `Rgb` directly must supply the new `a` field or use `Rgb::new(r, g, b)` for opaque colors.
* Existing `.csvpo` caches rebuild automatically. The csvp parser remains at 0.2.2.

## v0.10.0

Changes since v0.8.0, the previous published release.

### Features

* Try csv++ in the [browser playground](https://patrickomatic.github.io/csv-plus-plus/playground.html) and download CSV or Excel files. The WebAssembly build supports in-memory imports.
* Choose an input delimiter with `--delimiter` or `-d`. Use `-d '\t'` for tab-separated input. CSV output still uses commas.
* Install native builds with the new shell and PowerShell installers.

### Fixes

* Reevaluate imported modules and command-line values on every compilation. Loading caches from another working directory now works, and editing a nested import no longer hangs the compiler.
* Preserve existing rows and columns in safe CSV updates, and keep dotted filenames intact in backups.
* Apply row and column offsets to generated references and output across CSV, Excel and Google Sheets.
* Correct Excel note positions and colors, preserve unrelated validation rules, and send Google Sheets updates to the selected tab and the correct rows across batches.

### Compatibility

* The compiler rebuilds old `.csvpo` files automatically using the new postcard cache format.
* The `csvp` 0.2.2 parser preserves trailing empty fields and rejects unterminated quoted fields.
* The default build includes the CLI and Google Sheets. The browser build uses `--no-default-features --features wasm` and omits Google Sheets.

## v0.8.0

### Features

* Slashes are no longer needed to separate cell options
    - `[[text=bold halign=left]]` is now equivalent to `[[text=bold/halign=left]]`.
* Support for multi-line cells
* Support for text wrapping cell option (i.e. `[[wrap=clip]]` to clip the text in a cell)
* [csv++ User Guide](https://patrickomatic.github.io/csv-plus-plus/)
* Switch to custom CSV parser (`csvp`)
* Switch from CBOR to bincode for object file serialization

### **Breaking Changes**

* Added enum variant `Error::CsvParseError`
* Renamed `Options` to `Config`
* Modules made crate-private:
    - `BorderSide`
    - `BorderStyle`
    - `Cell`
    - `Config`
    - `Fill`
    - `HorizontalAlign`
    - `NumberFormat`
    - `Output`
    - `CompilationTarget`
    - `TextFormat`
    - `VerticalAlign`

### Deprecated Features

* You should no longer use `/` to separate cell options

### Dependency Updates


## v0.7.0

### Features

* Build a statically-linked `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl` for people
  who are on a system with an outdated glibc
* Quoting rules for single and double quoted strings have changed to align with OpenFormula and how
  popular spreadsheet programs do it.  Rather than using a backslash like `"a \"quote\""` or 
  `'a \'quote\''` you just double the character.  So `"a ""quote"""` and `'a ''quote'''`.
* Builds for more platforms:
  - aarch64-unknown-linux-musl
  - i686-unknown-linux-gnu
  - i686-unknown-linux-musl
  - i686-pc-windows-gnu
  - x86\_64-unknown-linux-musl
* Switch from `a1_notation` crate to `a1`

### Bugfixes

* Fix a bug causing double-quoted strings (i.e, `""foo""`)

### **Breaking Changes**

* Double-quoted strings now use double-quote (`""`) to escape a single-quote.  Previously it used 
  `\"` to escape.
