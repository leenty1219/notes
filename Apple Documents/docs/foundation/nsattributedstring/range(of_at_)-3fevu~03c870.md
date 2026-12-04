---
title: "range(of:at:)"
path: /documentation/foundation/nsattributedstring/range(of:at:)-3fevu
url: https://developer.apple.com/documentation/foundation/nsattributedstring/range(of:at:)-3fevu
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# range(of:at:)

*Instance Method*

Returns the range of the specified text table that contains the specified location.

**Availability:** macOS 10.0+

```swift
func range(of table: NSTextTable, at location: Int) -> NSRange
```

## Parameters

- `table`: The text table.
- `location`: The location.

## Return Value

Returns the range of `table` that contains `location`.

## See Also

### Calculating ranges for common elements

- [`itemNumber(in:at:)`](itemnumber(in_at_)~805f1a.md) — Returns the index of the item at the specified location within the list.
- [`range(of:at:)`](range(of_at_)-1wrcp~477758.md) — Returns the range of the individual text block that contains the specified location.
- [`range(of:at:)`](range(of_at_)-6um0x~5fb864.md) — Returns the range of the specified text list that contains the specified location.
