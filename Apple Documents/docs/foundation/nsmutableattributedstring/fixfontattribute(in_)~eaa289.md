---
title: "fixFontAttribute(in:)"
path: /documentation/foundation/nsmutableattributedstring/fixfontattribute(in:)
url: https://developer.apple.com/documentation/foundation/nsmutableattributedstring/fixfontattribute(in:)
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# fixFontAttribute(in:)

*Instance Method*

Fixes the font attribute in the specified range and assigns default fonts where appropriate.

**Availability:** macOS 10.0+

```swift
func fixFontAttribute(in range: NSRange)
```

## Parameters

- `range`: The range of characters.

## Discussion

This method assigns default fonts to characters with illegal fonts for their scripts and corrects other font attribute assignments. For example, Kanji characters assigned a Latin font are reassigned an appropriate Kanji font. Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if any part of `range` lies beyond the end of the receiver’s characters.

## See Also

### Fixing Attributes After Changes

- [`fixAttributes(in:)`](fixattributes(in_)~4ee3c9.md) — Cleans up font, paragraph style, and attachment attributes within the given range.
- [`fixAttachmentAttribute(in:)`](fixattachmentattribute(in_)~ea5449.md) — Cleans up attachment attributes in the specified range and removes all attachment attributes assigned to characters except the designated attachment character.
- [`fixParagraphStyleAttribute(in:)`](fixparagraphstyleattribute(in_)~c4e9a9.md) — Fixes the paragraph style attributes in the specified range and assigns a paragraph style to all characters in the paragraph.
