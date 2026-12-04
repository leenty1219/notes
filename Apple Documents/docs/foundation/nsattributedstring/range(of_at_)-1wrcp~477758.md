---
title: "range(of:at:)"
path: /documentation/foundation/nsattributedstring/range(of:at:)-1wrcp
url: https://developer.apple.com/documentation/foundation/nsattributedstring/range(of:at:)-1wrcp
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# range(of:at:)

*Instance Method*

Returns the range of the individual text block that contains the specified location.

**Availability:** macOS 10.0+

```swift
func range(of block: NSTextBlock, at location: Int) -> NSRange
```

## Parameters

- `block`: The text block.
- `location`: The location in the text block.

## Return Value

The range of the text block containing the location.

## See Also

### Calculating ranges for common elements

- [`itemNumber(in:at:)`](itemnumber(in_at_)~805f1a.md) — Returns the index of the item at the specified location within the list.
- [`range(of:at:)`](range(of_at_)-6um0x~5fb864.md) — Returns the range of the specified text list that contains the specified location.
- [`range(of:at:)`](range(of_at_)-3fevu~03c870.md) — Returns the range of the specified text table that contains the specified location.
