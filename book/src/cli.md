# Using the CLI

The most common use of the CLI is just to compile a csv++ source file to you desired target.  The
target is inferred from the CLI options.  Given that you have your source code in `my_sheet.csvpp`:

## Building to Excel

```sh
$ csvpp -o my_sheet.xlsx my_sheet.csvpp
```

## Building to Google Sheets

```sh
$ csvpp --google-sheet-id "the-google-sheet-id" my_sheet.csvpp
```

This assumes that you have [set up Google Sheets access](./installation.md#google-sheets-setup).

## Building to CSV

While you will lose all formatting options, you can also compile back to CSV:

```sh
$ csvpp -o my_sheet.csv my_sheet.csvpp
```

## Reading syntax errors

A single run can report errors in several definitions and cells. For example, try compiling this file.

```csvpp
price := 5 +
tax := (0.08
---
Tea,=1+,[[fontsize=999]]Total
```

The compiler reports a missing operand on line 1, a missing closing parenthesis on line 2,
an incomplete formula in B1 and an invalid font size in C1. Fix the errors and rerun the same command.
A syntax error leaves your output file untouched.

Expressions can span lines. A new declaration on a later line gives the parser a place to restart
after an unfinished expression. In the CSV section it can restart at the next cell, provided the
CSV itself is well formed. Fix broken CSV quoting first if it prevents the compiler from finding the cells.

## Input delimiters

Use `-d` or `--delimiter` to choose a single character instead of the default comma.
For example, save this pipe-delimited sheet as `products.csvpp`.

```csvpp
Product Name   | Quantity  | Cost
"Tea | coffee" | [[var=q]] | =q * 5
```

```sh
$ csvpp --delimiter '|' -o products.xlsx products.csvpp
```

Quote a field that contains the delimiter. For a tab-separated sheet, use a literal tab
or `\t`.

```sh
$ csvpp -d '\t' -o sales.csv sales.csvpp
```

This setting applies to the CSV section of the input and its imports. Function arguments
still use commas, and CSV output remains comma-separated. Switching delimiters causes
cached modules to be reparsed.

## Updating existing files and sheets

Use `--safe` to keep existing values and fill empty cells. In CSV files this
also preserves rows and columns beyond the input. Use `--backup` to save a
copy of an existing target before writing.

`--x-offset` counts columns and `--y-offset` counts rows, both starting at zero.
For example, this writes the first input cell at C2 and shifts generated
variable references with it.

```sh
$ csvpp -x 2 -y 1 -o report.xlsx my_sheet.csvpp
```

For Google Sheets, `--sheet-name` selects an existing tab by title. Without
it, csv++ uses the first tab. A missing named tab produces an error.

## Cached inputs

The compiler caches parsed source in `.csvpo` files alongside the inputs.
It evaluates imports and `--key-values` on each run. Use `--no-cache` to
skip both reading and writing the cache.

## Increasing Verbosity

If you're having trouble debugging an issue, you can increase the verbosity of the output by adding
the `-vvvv` option.
