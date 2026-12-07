---
title: "setAlignment(_:range:)"
path: /documentation/foundation/nsmutableattributedstring/setalignment(_:range:)
url: https://developer.apple.com/documentation/foundation/nsmutableattributedstring/setalignment(_:range:)
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# setAlignment(_:range:)

*Instance Method*

Sets the alignment characteristic of the paragraph style attribute for the specified range of text.

**Availability:** macOS 10.0+

```swift
func setAlignment(_ alignment: NSTextAlignment, range: NSRange)
```

## Parameters

- `alignment`: The alignment to use.
- `range`: The range of characters.

## Discussion

When attribute fixing takes place, this change will affect only paragraphs whose first character was included in `range`. Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if any part of `range` lies beyond the end of the receiver’s characters.

## See Also

### Related Documentation

- [`fixParagraphStyleAttribute(in:)`](fixparagraphstyleattribute(in_)~c4e9a9.md) — Fixes the paragraph style attributes in the specified range and assigns a paragraph style to all characters in the paragraph.

### Changing Attributes

- [`setAttributes(_:range:)`](setattributes(__range_)~31dde7.md) — Sets the attributes for the characters in the specified range to the specified attributes.
- [`addAttribute(_:value:range:)`](addattribute(__value_range_)~ed0844.md) — Adds an attribute with the given name and value to the characters in the specified range.
- [`addAttributes(_:range:)`](addattributes(__range_)~fbb73e.md) — Adds the given collection of attributes to the characters in the specified range.
- [`removeAttribute(_:range:)`](removeattribute(__range_)~baecd5.md) — Removes the named attribute from the characters in the specified range.
- [`applyFontTraits(_:range:)`](applyfonttraits(__range_)~8c1049.md) — Applies the specified font-related attributes to characters in the string.
- [`setBaseWritingDirection(_:range:)`](setbasewritingdirection(__range_)~7216e1.md) — Sets the base writing direction for the characters to the specified direction.
- [`subscriptRange(_:)`](subscriptrange(__)~4f7e13.md) — Decrements the value of the superscript attribute for characters in the specified range by one.
- [`superscriptRange(_:)`](superscriptrange(__)~8a626e.md) — Increments the value of the superscript attribute for characters in the specified range by one.
- [`unscriptRange(_:)`](unscriptrange(__)~b28313.md) — Removes the superscript attribute from the characters in the specified range.
