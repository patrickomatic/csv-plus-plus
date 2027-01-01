# Modules

A module is a `.csvpp` file. Use modules to share constants and functions
across sheets. For example, a box office can keep the ticket price in one
file and use it in several reports.

## Requiring Modules

Save the price and the function in `tickets.csvpp`. The separator ends the
code section. This module needs no spreadsheet rows.

```csvpp
price := 12
fn ticket_cost(count) count * price
---
```

In the same directory, create `orders.csvpp`. Write `use tickets` above
the separator, leaving off the `.csvpp` extension.

```csvpp
use tickets
---
Customer,Tickets,Total
Sam,[[var=qty]]=3,=ticket_cost(qty)
```

Run `csvpp -o orders.xlsx orders.csvpp`. Excel receives the formula
`=(B2 * 12)` in C2. When you change the price in `tickets.csvpp`, recompile
the report to pick up the new value.

A `use` statement brings the imported module's code-section variables and
functions into scope. A definition in the importing file takes precedence
over an imported name. Imports are direct. If `tickets` imports `fees`,
add `use fees` to `orders.csvpp` to call a function from `fees` there.

## The Main Module

The file you pass to `csvpp` is the main module. Only its spreadsheet rows
appear in the output. Importing another file does not create a worksheet or
make its `[[var=...]]` cells available. To link cells on different tabs,
see [Building a Multi-Sheet Workbook](../common_patterns.md#building-a-multi-sheet-workbook).
