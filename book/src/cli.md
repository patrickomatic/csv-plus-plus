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

## Increasing Verbosity

If you're having trouble debugging an issue, you can increase the verbosity of the output by adding
the `-vvvv` option.
