# Cell & Row Options

## Options

You can change the formatting of a cell or row, bind cells to variables, apply validation, change
alignment, etc. All of the normal rules of CSV apply with the addition that each cell can have 
options specified in `[[`/`]]` for cells and `![[`/`]]` for rows:

```csvpp
foo,[[...]]bar,baz
```

specifying formatting or various other options to the cell.  Additionally a row can start with:

```csvpp
![[...]]foo,bar,baz
```

which will apply to all cells in the row.


### Named styles

Define a style on one line in the code section, then use `#name` inside cell or row options.
For example, you can give the header row a background color and highlight low stock counts.

```csvpp
heading := [[text=bold color=DBF5EA]]
low := [[fontcolor=B42318 text=bold]]
---
![[#heading]]Item,Stock
Tea,42
Coffee,[[#low note='Reorder soon']]3
Cocoa,[[#low fontsize=14]]2
```

Try the **Excel styles** example in the playground and download the Excel file to see the formatting.
CSV output keeps the values and formulas and drops the formatting.

- Use `![[#heading]]` for a whole row or `[[#heading]]` for one cell. A line starting with `#` is still a comment.
- Options apply from left to right. For example, `[[#heading #low fontsize=14]]` combines two styles and sets the font size last. Text effects and border sides accumulate. Cells inherit the row's formatting first.
- Styles accept colors, font settings, text effects, borders, alignment, wrapping and number formats. Put `var`, `fill`, `lock`, `note` and `validate` directly on the row or cell where they apply.
- Style names are case-sensitive and local to the file. Define each name once. Combine styles where you use them.

### Colors and opacity

Use hex colors for `color` (fill), `fontcolor` and `bordercolor`. The leading `#` is optional.
Append an alpha channel to control opacity.

| Format | Example | Result |
| --- | --- | --- |
| RGB or RRGGBB | `#F00` or `FF0000` | Opaque red |
| RGBA | `#F008` | Red with opacity `88` (about 53%) |
| RRGGBBAA | `#FF000080` | Red with opacity `80` (about 50%) |

Alpha runs from `00` (transparent) to `FF` (opaque). Shorthand doubles each digit, so
`#F008` means `#FF000088`.

```csvpp
low := [[color=#B423181A fontcolor=B42318 border=bottom bordercolor=B4231880]]
---
Item,Stock
Coffee,[[#low]]3
```

Excel and Google Sheets have limited support for transparency in cell styles.
csv++ blends the fill over white, then blends the font and borders over the resulting fill.
It saves solid colors, so changing the background in the spreadsheet later won't recompute the blend.
Transparent text still leaves the cell value accessible.

### All Options

#### border = all | top | bottom | left | right
Sets a border on the given side (or all four sides if `all`). Can be repeated multiple times to set 
multiple borders.

##### Alias
`b = a | t | b | l | r`


#### bordercolor = HEX\_COLOR
The color of the border, using a [hex color with optional opacity](#colors-and-opacity).

##### Alias
`bc = HEX_COLOR`


#### borderstyle = dashed | dotted | double | solid | solid\_medium | solid\_thick
The style of the border. `solid` is the default if a border is set and it is not specified.

##### Alias
`bs = dash | dot | dbl | 1 | 2 | 3`


#### color = HEX\_COLOR
The color of the cell, using a [hex color with optional opacity](#colors-and-opacity).

##### Alias
`c = HEX_COLOR`


#### fill
#### fill = AMOUNT
Duplicate the row `AMOUNT` times.  If `AMOUNT` is not supplied, the row will be repeated for the rest of the sheet.

##### Alias
`f = AMOUNT` (optional)


#### fontcolor = HEX\_COLOR
The color of the font, using a [hex color with optional opacity](#colors-and-opacity).

##### Alias
`fc = HEX_COLOR`


#### fontfamily = Arial | Helvetica | ...
The font family to use.  It must be a valid font, compatible with your target spreadsheet

##### Alias
`ff = FONT_FAMILY`


#### fontsize = INTEGER
The font size to use, as a whole number.

##### Alias
`fs = INTEGER`


#### halign = left | center | right
The horizontal alignment.

##### Alias
`ha = l | c | r`


#### lock
Use `[[lock]]` on a cell or `![[lock]]` on a row. This example protects the headings and the total while leaving the quantity and price editable.

```csvpp
![[lock]]Quantity,Price,Total
2,5,[[lock]]=A2 * B2
```

Row locks cover the cells written in that row. Offsets move the locks with the data.
The compiler can still update locked cells. Use `--safe` to skip occupied cells on subsequent writes.

- **Excel** enables worksheet protection without setting a password. On a newly protected sheet, unmarked cells stay editable. Excel users can turn off sheet protection. Existing protected templates retain their own protection settings.
- **Google Sheets** creates protected ranges labeled `csv++:lock:v1`. The account running the compiler must have permission to manage protections. The sheet owner and authorized editors can still edit protected cells. Leave the label intact so csv++ can update its ranges on later writes.
- **CSV** stores only values and formulas and cannot enforce locks.

For locks created by csv++, remove the option and overwrite the same cells to make them editable again. Locking protects against accidental edits. It does not hide data.

##### Alias
`l`


#### note = STRING
A note to associate with the cell. The `STRING` should be quoted with single quotes and you can escape quotes like: `note='You\\'re taking a note'`

##### Alias
`n = STRING`


#### numberformat = currency | date | datetime | number | percent | text | time | scientific
The number format to apply to the cell.

##### Alias
`nf = c | d | dt | n | p | text | t | s`


#### text = bold | italic | strikethrough | underline
Applies the given format. Can be repeated multiple times to set multiple formats.

##### Alias
`t = b | i | s | u`


#### validate
Validations that can be applied to the data in the cell.

* `validate=custom(FORMULA)` (alias: `validate=c(FORMULA)`)
* `validate=date_after(DATE)` (alias: `validate=date_gt(DATE)`)
* `validate=date_before(DATE)` (alias: `validate=date_lt(DATE)`)
* `validate=date_between(DATE DATE)` (alias: `validate=date_btwn(DATE DATE)`)
* `validate=date_equal_to(DATE)` (alias: `validate=date_eq(DATE)`)
* `validate=in_list(..)`
* `validate=in_range(A1)`
* `validate=date_is_valid` (alias: `validate=is_date`)
* `validate=is_valid_email` (alias: `validate=is_email`)
* `validate=is_valid_url` (alias: `validate=is_url`)
* `validate=date_not_between(DATE DATE)` (alias: `validate=date_nbtwn(DATE DATE)`)
* `validate=date_on_or_after(DATE)` (alias: `validate=date_gte(DATE)`)
* `validate=date_on_or_before(DATE)` (alias: `validate=date_lte(DATE)`)
* `validate=number_between(NUMBER NUMBER)` (alias: `validate=number_btwn(NUMBER NUMBER)`)
* `validate=number_equal_to(NUMBER)` (alias: `validate=number_eq(NUMBER)`)
* `validate=number_greater_than(NUMBER)` (alias: `validate=number_gt(NUMBER)`)
* `validate=number_greater_than_or_equal_to(NUMBER)` (alias: `validate=number_gte(NUMBER)`)
* `validate=number_less_than(NUMBER)` (alias: `validate=number_lt(NUMBER)`)
* `validate=number_less_than_or_equal_to(NUMBER)` (alias: `validate=number_lte(NUMBER)`)
* `validate=number_not_between(NUMBER NUMBER)` (alias: `validate=number_nbtwn(NUMBER NUMBER)`)
* `validate=number_not_equal_to(NUMBER)` (alias: `validate=number_neq(NUMBER)`)
* `validate=text_contains(TEXT)`
* `validate=text_does_not_contain(TEXT)`
* `validate=text_equal_to(TEXT)` (alias: `text_eq`)


#### valign = bottom | center | top
The vertical alignment.

##### Alias
`va = b | c | t`


#### var = VARIABLE\_ID
Bind a variable (specified by `VARIABLE_ID`) to reference this cell.

##### Alias
`v = VARIABLE_ID`


#### wrap = wrap | overflow | clip
Whether to wrap the text in the cell.  By default it is `wrap`

##### Alias
`w = w | o | c`


### Examples

* Align the second cell left, align the last cell to the center and make it bold and italicized:

```csvpp
Date,[[ha=l]]Amount,Quantity,[[ha=c t=b t=i]]Price
```

* Underline and center-align an entire row:

```csvpp
![[ha=c t=u]]Date,Amount,Quantity,Price
```

* A header for the first row, then some formulas that repeat for each row for the rest of the 
spreadsheet:

```csvpp
![[ha=c t=b]]Date   ,Price          ,Quantity           ,Profit
![[fill]]           ,[[var=price]]  ,[[var=quantity]]   ,"=MULTIPLY(price, quantity)"
```
