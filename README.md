[![crates.io](https://img.shields.io/crates/v/csvpp.svg)](https://crates.io/crates/csvpp)
[![github workflow](https://github.com/patrickomatic/csv-plus-plus/actions/workflows/rust.yml/badge.svg)](https://github.com/patrickomatic/csv-plus-plus/actions)
[![dependency status](https://deps.rs/repo/github/patrickomatic/csv-plus-plus/status.svg)](https://deps.rs/repo/github/patrickomatic/csv-plus-plus)
[![codecov](https://codecov.io/github/patrickomatic/csv-plus-plus/graph/badge.svg?token=RWNEXNQT91)](https://codecov.io/github/patrickomatic/csv-plus-plus)

# csv++

Write a spreadsheet in plain text, track changes in Git, and compile it to
Excel, Google Sheets, or CSV.

[Try it in your browser](https://patrickomatic.github.io/csv-plus-plus/playground.html)
or [install the CLI](https://patrickomatic.github.io/csv-plus-plus/installation.html).

## A ticket order sheet

Tickets cost $12 each. You want a blank row for each customer, a formula
that works out what they owe, and a grand total at the bottom. Save this as
`orders.csvpp`.

```csvpp
price := 12
fn ticket_cost(count) count * price
---
![[text=bold]]Customer,Tickets,Total
![[fill=3]],[[var=qty]],[[var=amount]]=ticket_cost(qty)
Total,,=SUM(amount)
```

```sh
csvpp -o orders.xlsx orders.csvpp
```

Open the workbook and enter `3` in B2. Excel calculates `36` in C2 and
includes it in the grand total. Here are the formulas csv++ wrote.

|   | A | B | C |
|---|---|---|---|
| 1 | **Customer** | **Tickets** | **Total** |
| 2 | | | `=(B2 * 12)` |
| 3 | | | `=(B3 * 12)` |
| 4 | | | `=(B4 * 12)` |
| 5 | Total | | `=SUM(C2:C4)` |

Above `---`, you define the price and a function. Below it, each line is a
CSV row with optional instructions. The first row gets a bold header.
`![[fill=3]]` repeats the order row three times.

Inside the fill, `qty` points to the ticket count on the current row.
Outside the fill, `amount` refers to the whole column of order totals.
**Change `fill=3` to `fill=30`** and the grand total automatically becomes
`=SUM(C2:C31)`.

## Where to go next

* [Share prices and functions between files](https://patrickomatic.github.io/csv-plus-plus/language_reference/modules.html)
* [Build a workbook with multiple tabs](https://patrickomatic.github.io/csv-plus-plus/common_patterns.html)
* [Style cells and validate input](https://patrickomatic.github.io/csv-plus-plus/language_reference/cell_and_row_options.html)
* [Use the CLI with CSV, Excel, or Google Sheets](https://patrickomatic.github.io/csv-plus-plus/cli.html)

## Project resources

* [User Guide](https://patrickomatic.github.io/csv-plus-plus/)
* [Installation](https://patrickomatic.github.io/csv-plus-plus/installation.html)
* [Examples](https://github.com/patrickomatic/csvpp-examples)
* [Changelog](docs/CHANGELOG.md)
* [Want to Contribute?](docs/CONTRIBUTING.md)
* [csvpp on crates.io](https://crates.io/crates/csvpp)
