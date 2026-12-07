---
title: "usesScreenFontsDocumentAttribute"
path: /documentation/foundation/nsattributedstring/key/usesscreenfontsdocumentattribute
url: https://developer.apple.com/documentation/foundation/nsattributedstring/key/usesscreenfontsdocumentattribute
kind: property
module: Foundation
platforms: "macOS 10.8+ (deprecated 10.11)"
---

# usesScreenFontsDocumentAttribute

*Type Property*

The screen fonts attribute.

**Availability:** macOS 10.8+ (deprecated 10.11)

```swift
static let usesScreenFontsDocumentAttribute: NSAttributedString.Key
```

## Discussion

The value of this attribute is an [`NSNumber`](../../nsnumber.md) object containing a Boolean; this attribute corresponds to the [`usesScreenFonts`](../../../appkit/nslayoutmanager/usesscreenfonts.md) method of [`NSLayoutManager`](../../../appkit/nslayoutmanager.md); if absent, follows the system default setting.

## See Also

### Deprecated Keys

- [`expansion`](expansion.md) — The expansion factor of the text. *(deprecated)*
- [`obliqueness`](obliqueness.md) — The obliqueness of the text. *(deprecated)*
- [`verticalGlyphForm`](verticalglyphform.md) — The vertical glyph form of the text. *(deprecated)*
- [`characterShapeAttributeName`](charactershapeattributename.md) — The character shape attribute. *(deprecated)*
