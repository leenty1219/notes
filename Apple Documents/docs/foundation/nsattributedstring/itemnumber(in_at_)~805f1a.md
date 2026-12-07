---
title: "itemNumber(in:at:)"
path: /documentation/foundation/nsattributedstring/itemnumber(in:at:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/itemnumber(in:at:)
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# itemNumber(in:at:)

*Instance Method*

Returns the index of the item at the specified location within the list.

**Availability:** macOS 10.0+

```swift
func itemNumber(in list: NSTextList, at location: Int) -> Int
```

## Parameters

- `list`: The text list.
- `location`: The location of the item.

## Return Value

Returns the index within the list.

## See Also

### Calculating ranges for common elements

- [`range(of:at:)`](range(of_at_)-1wrcp~477758.md) — Returns the range of the individual text block that contains the specified location.
- [`range(of:at:)`](range(of_at_)-6um0x~5fb864.md) — Returns the range of the specified text list that contains the specified location.
- [`range(of:at:)`](range(of_at_)-3fevu~03c870.md) — Returns the range of the specified text table that contains the specified location.
