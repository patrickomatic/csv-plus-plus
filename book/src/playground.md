# Playground

Edit the source to see the compiled sheet. Try changing `price` from `5` to `8`, then download the result as CSV or Excel.

<div id="csvpp-playground">Loading the editor… If it does not appear, enable JavaScript and open this page over HTTP or HTTPS.</div>
<script type="module" src="./playground/app.js"></script>

## Reading the preview

The first example defines a price above `---`. Below it, `[[var=qty]]` names the quantity cell. In the formula `=qty * price`, the compiler replaces `qty` with a cell address and `price` with the number you chose. The grid shows the **generated formulas**. Open the Excel file in a spreadsheet application to calculate them and see the formatting.

Choose **CSV** in the preview to see exactly what goes into the CSV download. The grid shows up to 100 rows and 30 columns. Downloads include the entire sheet. Browser compilation allows up to 100,000 cells, counting blank cells in the rectangular output.

## Trying imports

Choose **Modules** and switch between `main.csvpp` and `rates.csvpp`. Change the rate in the second file and watch the formula in the first sheet update. To create a module, click **+ File**, give it a name such as `prices`, and add `use prices` above the separator in `main.csvpp`. See [Modules](language_reference/modules.md) for the syntax.

The delimiter selector applies to all files. Output CSV always uses commas. Examples keep separate edits until you reload the page. **Reset** restores just the selected example.

## Running locally

The playground runs the Rust compiler in a Web Worker using WebAssembly. Your source stays in this tab. No files are uploaded or saved, and reloading discards your edits. Use the [CLI](cli.md) for Google Sheets, updating existing workbooks, or working with files on disk.

To build the playground from a checkout, run `make -C book open`. The first build installs the browser target and matching wasm-bindgen CLI if needed, then serves the book locally. Navigate to **Playground**. Opening the HTML directly from disk can block module and WebAssembly loading.

## Using the JavaScript API

Serve the generated `book/book/playground/` directory alongside your page. In a JavaScript module, import the wrapper and await the result. The first call loads the compiler automatically. Concurrent calls share the same initialization.

```js
import { compile_csv, compile_xlsx } from "./playground/csvpp.js";

const source = "use rates\n---\nTea|=price";
const options = {
  delimiter: "|",
  files: { "rates.csvpp": "price := 5\n---" }
};

const csv = await compile_csv(source, options);     // string
const xlsx = await compile_xlsx(source, options);   // Uint8Array
```

Both functions also work with just a source string. Catch rejected promises to display compiler errors. For larger sheets, use a worker as the playground does.
