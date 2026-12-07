---
title: "replaceCharacters(in:with:)"
path: /documentation/foundation/nsmutableattributedstring/replacecharacters(in:with:)-1uaw7
url: https://developer.apple.com/documentation/foundation/nsmutableattributedstring/replacecharacters(in:with:)-1uaw7
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# replaceCharacters(in:with:)

*Instance Method*

Replaces the characters and attributes in a given range with the characters and attributes of the given attributed string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func replaceCharacters(in range: NSRange, with attrString: NSAttributedString)
```

## Parameters

- `range`: The range of characters and attributes replaced.
- `attrString`: The attributed string whose characters and attributes replace those in the specified range.

## Discussion

Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if any part of `range` lies beyond the end of the receiver’s characters.

## See Also

### Changing Characters and Attributes

- [`append(_:)`](append(__)~1fd0af.md) — Adds the characters and attributes of a given attributed string to the end of the receiver.
- [`insert(_:at:)`](insert(__at_)~2422c5.md) — Inserts the characters and attributes of the given attributed string into the receiver at the given index.
- [`setAttributedString(_:)`](setattributedstring(__)~be2672.md) — Replaces the receiver’s entire contents with the characters and attributes of the given attributed string.
