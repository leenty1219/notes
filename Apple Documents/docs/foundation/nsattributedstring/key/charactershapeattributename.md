---
title: "characterShapeAttributeName"
path: /documentation/foundation/nsattributedstring/key/charactershapeattributename
url: https://developer.apple.com/documentation/foundation/nsattributedstring/key/charactershapeattributename
kind: property
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.11)"
---

# characterShapeAttributeName

*Type Property*

The character shape attribute.

**Availability:** macOS 10.0+ (deprecated 10.11)

```swift
static let characterShapeAttributeName: NSAttributedString.Key
```

## Discussion

An integer value. The value is interpreted as Apple Type Services `kCharacterShapeType selector + 1`.

The character shape feature type (`kCharacterShapeType`) is used when a single font contains different appearances for the same character shape, and these shapes are not traditionally treated as swashes. It is needed for languages such as Chinese that have both traditional and simplified character sets.

The default value is 0 (disable). 1 is `kTraditionalCharactersSelector,` and so on. Refer to `<ATS/SFNTLayoutTypes.h>` and Font Features in ATSUI Programming Guide for additional information.

## See Also

### Deprecated Keys

- [`expansion`](expansion.md) — The expansion factor of the text. *(deprecated)*
- [`obliqueness`](obliqueness.md) — The obliqueness of the text. *(deprecated)*
- [`verticalGlyphForm`](verticalglyphform.md) — The vertical glyph form of the text. *(deprecated)*
- [`usesScreenFontsDocumentAttribute`](usesscreenfontsdocumentattribute.md) — The screen fonts attribute. *(deprecated)*
