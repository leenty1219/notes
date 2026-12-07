---
title: "range(of:at:)"
path: /documentation/foundation/nsattributedstring/range(of:at:)-6um0x
url: https://developer.apple.com/documentation/foundation/nsattributedstring/range(of:at:)-6um0x
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# range(of:at:)

*Instance Method*

Returns the range of the specified text list that contains the specified location.

**Availability:** macOS 10.0+

```swift
func range(of list: NSTextList, at location: Int) -> NSRange
```

## Parameters

- `list`: The text list.
- `location`: The location in the text list.

## Return Value

The range of the given text list containing the location.

## See Also

### Calculating ranges for common elements

- [`itemNumber(in:at:)`](itemnumber(in_at_)~805f1a.md) — Returns the index of the item at the specified location within the list.
- [`range(of:at:)`](range(of_at_)-1wrcp~477758.md) — Returns the range of the individual text block that contains the specified location.
- [`range(of:at:)`](range(of_at_)-3fevu~03c870.md) — Returns the range of the specified text table that contains the specified location.
