---
title: "applyFontTraits(_:range:)"
path: /documentation/foundation/nsmutableattributedstring/applyfonttraits(_:range:)
url: https://developer.apple.com/documentation/foundation/nsmutableattributedstring/applyfonttraits(_:range:)
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# applyFontTraits(_:range:)

*Instance Method*

Applies the specified font-related attributes to characters in the string.

**Availability:** macOS 10.0+

```swift
func applyFontTraits(_ traitMask: NSFontTraitMask, range: NSRange)
```

## Parameters

- `traitMask`: The font attributes to apply. For information about the font traits you can apply, see [`NSFontManager`](../../appkit/nsfontmanager.md).
- `range`: The range of characters.

## Discussion

Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if any part of `range` lies beyond the end of the receiver’s characters.

## See Also

### Changing Attributes

- [`setAttributes(_:range:)`](setattributes(__range_)~31dde7.md) — Sets the attributes for the characters in the specified range to the specified attributes.
- [`addAttribute(_:value:range:)`](addattribute(__value_range_)~ed0844.md) — Adds an attribute with the given name and value to the characters in the specified range.
- [`addAttributes(_:range:)`](addattributes(__range_)~fbb73e.md) — Adds the given collection of attributes to the characters in the specified range.
- [`removeAttribute(_:range:)`](removeattribute(__range_)~baecd5.md) — Removes the named attribute from the characters in the specified range.
- [`setAlignment(_:range:)`](setalignment(__range_)~40bd9e.md) — Sets the alignment characteristic of the paragraph style attribute for the specified range of text.
- [`setBaseWritingDirection(_:range:)`](setbasewritingdirection(__range_)~7216e1.md) — Sets the base writing direction for the characters to the specified direction.
- [`subscriptRange(_:)`](subscriptrange(__)~4f7e13.md) — Decrements the value of the superscript attribute for characters in the specified range by one.
- [`superscriptRange(_:)`](superscriptrange(__)~8a626e.md) — Increments the value of the superscript attribute for characters in the specified range by one.
- [`unscriptRange(_:)`](unscriptrange(__)~b28313.md) — Removes the superscript attribute from the characters in the specified range.
