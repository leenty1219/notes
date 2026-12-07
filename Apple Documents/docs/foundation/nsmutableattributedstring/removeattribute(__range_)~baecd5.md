---
title: "removeAttribute(_:range:)"
path: /documentation/foundation/nsmutableattributedstring/removeattribute(_:range:)
url: https://developer.apple.com/documentation/foundation/nsmutableattributedstring/removeattribute(_:range:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeAttribute(_:range:)

*Instance Method*

Removes the named attribute from the characters in the specified range.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeAttribute(_ name: NSAttributedString.Key, range: NSRange)
```

## Parameters

- `name`: A string specifying the attribute name to remove. Attribute keys can be supplied by another framework or can be custom ones you define. For information about where to find the system-supplied attribute keys, see the overview section in [`NSAttributedString`](../nsattributedstring.md).
- `range`: The range of characters from which the specified attribute is removed.

## Discussion

Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if any part of `range` lies beyond the end of the receiver’s characters.

## See Also

### Changing Attributes

- [`setAttributes(_:range:)`](setattributes(__range_)~31dde7.md) — Sets the attributes for the characters in the specified range to the specified attributes.
- [`addAttribute(_:value:range:)`](addattribute(__value_range_)~ed0844.md) — Adds an attribute with the given name and value to the characters in the specified range.
- [`addAttributes(_:range:)`](addattributes(__range_)~fbb73e.md) — Adds the given collection of attributes to the characters in the specified range.
- [`applyFontTraits(_:range:)`](applyfonttraits(__range_)~8c1049.md) — Applies the specified font-related attributes to characters in the string.
- [`setAlignment(_:range:)`](setalignment(__range_)~40bd9e.md) — Sets the alignment characteristic of the paragraph style attribute for the specified range of text.
- [`setBaseWritingDirection(_:range:)`](setbasewritingdirection(__range_)~7216e1.md) — Sets the base writing direction for the characters to the specified direction.
- [`subscriptRange(_:)`](subscriptrange(__)~4f7e13.md) — Decrements the value of the superscript attribute for characters in the specified range by one.
- [`superscriptRange(_:)`](superscriptrange(__)~8a626e.md) — Increments the value of the superscript attribute for characters in the specified range by one.
- [`unscriptRange(_:)`](unscriptrange(__)~b28313.md) — Removes the superscript attribute from the characters in the specified range.
