---
title: "expansion"
path: /documentation/foundation/nsattributedstring/key/expansion
url: https://developer.apple.com/documentation/foundation/nsattributedstring/key/expansion
kind: property
module: Foundation
platforms: "iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 27.2)"
---

# expansion

*Type Property*

The expansion factor of the text.

**Availability:** iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 27.2)

```swift
static let expansion: NSAttributedString.Key
```

## Discussion

The value of this attribute is an [`NSNumber`](../../nsnumber.md) object containing a floating point value indicating the log of the expansion factor to be applied to glyphs. The default value is `0`, indicating no expansion.

## See Also

### Deprecated Keys

- [`obliqueness`](obliqueness.md) — The obliqueness of the text. *(deprecated)*
- [`verticalGlyphForm`](verticalglyphform.md) — The vertical glyph form of the text. *(deprecated)*
- [`characterShapeAttributeName`](charactershapeattributename.md) — The character shape attribute. *(deprecated)*
- [`usesScreenFontsDocumentAttribute`](usesscreenfontsdocumentattribute.md) — The screen fonts attribute. *(deprecated)*
