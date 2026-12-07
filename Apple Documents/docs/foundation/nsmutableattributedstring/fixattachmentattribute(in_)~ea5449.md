---
title: "fixAttachmentAttribute(in:)"
path: /documentation/foundation/nsmutableattributedstring/fixattachmentattribute(in:)
url: https://developer.apple.com/documentation/foundation/nsmutableattributedstring/fixattachmentattribute(in:)
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# fixAttachmentAttribute(in:)

*Instance Method*

Cleans up attachment attributes in the specified range and removes all attachment attributes assigned to characters except the designated attachment character.

**Availability:** macOS 10.0+

```swift
func fixAttachmentAttribute(in range: NSRange)
```

## Parameters

- `range`: The range of characters.

## Discussion

The method preserves the attachment attribute on the [`character`](../../appkit/nstextattachment/character.md) special character. The method raises a [`rangeException`](../nsexceptionname/rangeexception.md) if any part of `range` lies beyond the end of the string’s characters.

## See Also

### Fixing Attributes After Changes

- [`fixAttributes(in:)`](fixattributes(in_)~4ee3c9.md) — Cleans up font, paragraph style, and attachment attributes within the given range.
- [`fixFontAttribute(in:)`](fixfontattribute(in_)~eaa289.md) — Fixes the font attribute in the specified range and assigns default fonts where appropriate.
- [`fixParagraphStyleAttribute(in:)`](fixparagraphstyleattribute(in_)~c4e9a9.md) — Fixes the paragraph style attributes in the specified range and assigns a paragraph style to all characters in the paragraph.
