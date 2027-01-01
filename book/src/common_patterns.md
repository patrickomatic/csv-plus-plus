# Common Patterns

## Building a Multi-Sheet Workbook

Suppose you want one tab for daily ticket sales and another for the weekend
total. Give each tab its own source file and compile both to the same Excel
workbook.

Save the daily counts in `sales.csvpp`. The leading `=` makes each count a
number that Excel can sum.

```csvpp
![[text=bold]]Day,Tickets
Friday,=8
Saturday,=12
```

Save the total in `summary.csvpp`.

```csvpp
Tickets sold,=SUM(Sales!B2:B3)
```

Run these commands in order from the directory containing both files.

```sh
csvpp --sheet-name Sales -o weekend.xlsx sales.csvpp
csvpp --sheet-name Summary -o weekend.xlsx summary.csvpp
```

The first command creates `weekend.xlsx` with a **Sales** tab. The second
opens the same workbook and adds **Summary**. If you change the daily counts,
rerun just the first command to update **Sales**.

## Referencing Another Sheet in the Same Workbook

Use the tab name, an exclamation mark, and a cell address or range.
In the example above, `Sales` comes from `--sheet-name Sales`. Use simple
tab names without spaces so you can write the reference directly.

| Formula on Summary | What Excel displays |
| --- | --- |
| `=Sales!B2` | Friday's count, 8 |
| `=Sales!B3` | Saturday's count, 12 |
| `=SUM(Sales!B2:B3)` | The weekend total, 20 |

Try changing B2 on **Sales** to 10 in Excel. The total on **Summary**
updates to 22 because csv++ wrote a formula that points to the other tab.

Use [`use`](language_reference/modules.md) when you want to share a function
or constant between source files. A sheet reference reads cells in the
finished workbook, so it needs no import.

## Build Systems

A Makefile can keep both commands together. Save this as `Makefile` next to
the two source files. Indent each command with a tab.

```makefile
weekend.xlsx: sales.csvpp summary.csvpp
	csvpp --sheet-name Sales -o $@ sales.csvpp
	csvpp --sheet-name Summary -o $@ summary.csvpp
```

Run `make` to rebuild the workbook when either file changes. Keeping both
commands in one recipe ensures they run in order, even with `make -j`.
If either sheet imports another file, add it to the prerequisites on the
first line so edits to that file also trigger a rebuild.

See the [csv++ examples repository](https://github.com/patrickomatic/csvpp-examples)
for more projects.
