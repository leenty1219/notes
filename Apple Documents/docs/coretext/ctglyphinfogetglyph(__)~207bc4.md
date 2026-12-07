---
title: "CTGlyphInfoGetGlyph(_:)"
path: /documentation/coretext/ctglyphinfogetglyph(_:)
url: https://developer.apple.com/documentation/coretext/ctglyphinfogetglyph(_:)
kind: func
module: Core Text
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CTGlyphInfoGetGlyph(_:)

*Function*

Retrieves the glyph for a glyph info, if that object exists.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CTGlyphInfoGetGlyph(_ glyphInfo: CTGlyphInfo) -> CGGlyph
```

## Parameters

- `glyphInfo`: The glyph info object from which to get the glyph.

## Return Value

A [`CGGlyph`](../coregraphics/cgglyph.md) value, if the glyph info object was created with a font; otherwise, `0`.

## See Also

### Getting GlyphInfo Data

- [`CTGlyphInfoGetGlyphName(_:)`](ctglyphinfogetglyphname(__)~610c91.md) — Retrieves the glyph name for a glyph info object, if that object exists.
- [`CTGlyphInfoGetCharacterIdentifier(_:)`](ctglyphinfogetcharacteridentifier(__)~dffc10.md) — Gets the character identifier for a glyph info object.
- [`CTGlyphInfoGetCharacterCollection(_:)`](ctglyphinfogetcharactercollection(__)~a834ea.md) — Gets the character collection for a glyph info object.
