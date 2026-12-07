---
title: "addAttribute(_:value:range:)"
path: /documentation/foundation/nsmutableattributedstring/addattribute(_:value:range:)
url: https://developer.apple.com/documentation/foundation/nsmutableattributedstring/addattribute(_:value:range:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addAttribute(_:value:range:)

*Instance Method*

Adds an attribute with the given name and value to the characters in the specified range.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func addAttribute(_ name: NSAttributedString.Key, value: Any, range: NSRange)
```

## Parameters

- `name`: A string specifying the attribute name. Attribute keys can be supplied by another framework or can be custom ones you define. For information about the system-supplied attribute keys, see the Constants section in [`NSAttributedString`](../nsattributedstring.md).
- `value`: The attribute value associated with `name`.
- `range`: The range of characters to which the specified attribute/value pair applies.

## Discussion

You may assign any `name`/`value` pair you wish to a range of characters. Raises an [`invalidArgumentException`](../nsexceptionname/invalidargumentexception.md) if `name` or `value` is `nil` and an [`rangeException`](../nsexceptionname/rangeexception.md) if any part of `range` lies beyond the end of the receiver’s characters.

## See Also

### Changing Attributes

- [`setAttributes(_:range:)`](setattributes(__range_)~31dde7.md) — Sets the attributes for the characters in the specified range to the specified attributes.
- [`addAttributes(_:range:)`](addattributes(__range_)~fbb73e.md) — Adds the given collection of attributes to the characters in the specified range.
- [`removeAttribute(_:range:)`](removeattribute(__range_)~baecd5.md) — Removes the named attribute from the characters in the specified range.
- [`applyFontTraits(_:range:)`](applyfonttraits(__range_)~8c1049.md) — Applies the specified font-related attributes to characters in the string.
- [`setAlignment(_:range:)`](setalignment(__range_)~40bd9e.md) — Sets the alignment characteristic of the paragraph style attribute for the specified range of text.
- [`setBaseWritingDirection(_:range:)`](setbasewritingdirection(__range_)~7216e1.md) — Sets the base writing direction for the characters to the specified direction.
- [`subscriptRange(_:)`](subscriptrange(__)~4f7e13.md) — Decrements the value of the superscript attribute for characters in the specified range by one.
- [`superscriptRange(_:)`](superscriptrange(__)~8a626e.md) — Increments the value of the superscript attribute for characters in the specified range by one.
- [`unscriptRange(_:)`](unscriptrange(__)~b28313.md) — Removes the superscript attribute from the characters in the specified range.
