---
title: "CTGlyphInfoGetCharacterIdentifier(_:)"
path: /documentation/coretext/ctglyphinfogetcharacteridentifier(_:)
url: https://developer.apple.com/documentation/coretext/ctglyphinfogetcharacteridentifier(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTGlyphInfoGetCharacterIdentifier(_:)

*Function*

Gets the character identifier for a glyph info object.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTGlyphInfoGetCharacterIdentifier(_ glyphInfo: CTGlyphInfo) -> CGFontIndex
```

## Parameters

- `glyphInfo`: The glyph info from which to get the character identifier. May not be `NULL`.

## Return Value

The character identifier of the given glyph info object.

## See Also

### Getting GlyphInfo Data

- [`CTGlyphInfoGetGlyphName(_:)`](ctglyphinfogetglyphname(__)~610c91.md) — Retrieves the glyph name for a glyph info object, if that object exists.
- [`CTGlyphInfoGetCharacterCollection(_:)`](ctglyphinfogetcharactercollection(__)~a834ea.md) — Gets the character collection for a glyph info object.
- [`CTGlyphInfoGetGlyph(_:)`](ctglyphinfogetglyph(__)~207bc4.md) — Retrieves the glyph for a glyph info, if that object exists.
