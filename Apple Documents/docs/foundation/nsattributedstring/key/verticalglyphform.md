---
title: "verticalGlyphForm"
path: /documentation/foundation/nsattributedstring/key/verticalglyphform
url: https://developer.apple.com/documentation/foundation/nsattributedstring/key/verticalglyphform
kind: property
module: Foundation
platforms: "iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 27.2)"
---

# verticalGlyphForm

*Type Property*

The vertical glyph form of the text.

**Availability:** iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 27.2)

```swift
static let verticalGlyphForm: NSAttributedString.Key
```

## Discussion

The value of this attribute is an [`NSNumber`](../../nsnumber.md) object containing an integer. The value `0` indicates horizontal text. The value `1` indicates vertical text. In iOS, horizontal text is always used and specifying a different value is undefined.

## See Also

### Deprecated Keys

- [`expansion`](expansion.md) — The expansion factor of the text. *(deprecated)*
- [`obliqueness`](obliqueness.md) — The obliqueness of the text. *(deprecated)*
- [`characterShapeAttributeName`](charactershapeattributename.md) — The character shape attribute. *(deprecated)*
- [`usesScreenFontsDocumentAttribute`](usesscreenfontsdocumentattribute.md) — The screen fonts attribute. *(deprecated)*
