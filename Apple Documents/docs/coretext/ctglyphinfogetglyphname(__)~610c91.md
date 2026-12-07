---
title: "CTGlyphInfoGetGlyphName(_:)"
path: /documentation/coretext/ctglyphinfogetglyphname(_:)
url: https://developer.apple.com/documentation/coretext/ctglyphinfogetglyphname(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTGlyphInfoGetGlyphName(_:)

*Function*

Retrieves the glyph name for a glyph info object, if that object exists.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTGlyphInfoGetGlyphName(_ glyphInfo: CTGlyphInfo) -> CFString?
```

## Parameters

- `glyphInfo`: The glyph info object from which to get the glyph name. This parameter must not be `NULL`.

## Return Value

A glyph name, if the glyph info object was created with a name; otherwise, `NULL`.

## See Also

### Getting GlyphInfo Data

- [`CTGlyphInfoGetCharacterIdentifier(_:)`](ctglyphinfogetcharacteridentifier(__)~dffc10.md) — Gets the character identifier for a glyph info object.
- [`CTGlyphInfoGetCharacterCollection(_:)`](ctglyphinfogetcharactercollection(__)~a834ea.md) — Gets the character collection for a glyph info object.
- [`CTGlyphInfoGetGlyph(_:)`](ctglyphinfogetglyph(__)~207bc4.md) — Retrieves the glyph for a glyph info, if that object exists.
