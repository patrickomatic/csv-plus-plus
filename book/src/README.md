# Introduction

csv++ compiles plain-text files into Excel workbooks, Google Sheets, or CSV.
You can keep the source in Git, review changes to formulas, and reuse the
same calculations in several reports.

[Open the playground](playground.md) and paste this ticket order into the editor.

```csvpp
price := 12
---
Customer,Tickets,Total
Sam,[[var=qty]]=3,=qty * price
```

The first line sets the ticket price. Below `---`, the rows describe the
sheet. The name `qty` points to B2, so the preview shows `=(B2 * 12)` in C2.
Download the Excel workbook to see the calculated total of 36. Change B2 to
4 in Excel and the total becomes 48.

To get started locally, [install the CLI](installation.md). Then learn how
to [repeat a row](language_reference/file_structure.md#fills),
[share code](language_reference/modules.md), or
[build a workbook with multiple tabs](common_patterns.md).
