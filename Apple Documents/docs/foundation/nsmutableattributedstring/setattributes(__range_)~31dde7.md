---
title: "setAttributes(_:range:)"
path: /documentation/foundation/nsmutableattributedstring/setattributes(_:range:)
url: https://developer.apple.com/documentation/foundation/nsmutableattributedstring/setattributes(_:range:)
kind: method
module: Foundation
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setAttributes(_:range:)

*Instance Method*

Sets the attributes for the characters in the specified range to the specified attributes.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setAttributes(_ attrs: [NSAttributedString.Key : Any]?, range: NSRange)
```

## Parameters

- `attrs`: A dictionary containing the attributes to set. Attribute keys can be supplied by another framework or can be custom ones you define. For information about the system-supplied attribute keys, see the Constants section in [`NSAttributedString`](../nsattributedstring.md).
- `range`: The range of characters whose attributes are set.

## Discussion

These new attributes replace any attributes previously associated with the characters in `range`. Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if any part of `range` lies beyond the end of the receiver’s characters.

To set attributes for a zero-length `NSMutableAttributedString` displayed in a text view, use the `NSTextView` method [`typingAttributes`](../../appkit/nstextview/typingattributes.md).

## See Also

### Changing Attributes

- [`addAttribute(_:value:range:)`](addattribute(__value_range_)~ed0844.md) — Adds an attribute with the given name and value to the characters in the specified range.
- [`addAttributes(_:range:)`](addattributes(__range_)~fbb73e.md) — Adds the given collection of attributes to the characters in the specified range.
- [`removeAttribute(_:range:)`](removeattribute(__range_)~baecd5.md) — Removes the named attribute from the characters in the specified range.
- [`applyFontTraits(_:range:)`](applyfonttraits(__range_)~8c1049.md) — Applies the specified font-related attributes to characters in the string.
- [`setAlignment(_:range:)`](setalignment(__range_)~40bd9e.md) — Sets the alignment characteristic of the paragraph style attribute for the specified range of text.
- [`setBaseWritingDirection(_:range:)`](setbasewritingdirection(__range_)~7216e1.md) — Sets the base writing direction for the characters to the specified direction.
- [`subscriptRange(_:)`](subscriptrange(__)~4f7e13.md) — Decrements the value of the superscript attribute for characters in the specified range by one.
- [`superscriptRange(_:)`](superscriptrange(__)~8a626e.md) — Increments the value of the superscript attribute for characters in the specified range by one.
- [`unscriptRange(_:)`](unscriptrange(__)~b28313.md) — Removes the superscript attribute from the characters in the specified range.
