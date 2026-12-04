---
title: "CTGlyphInfoGetCharacterCollection(_:)"
path: /documentation/coretext/ctglyphinfogetcharactercollection(_:)
url: https://developer.apple.com/documentation/coretext/ctglyphinfogetcharactercollection(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTGlyphInfoGetCharacterCollection(_:)

*Function*

Gets the character collection for a glyph info object.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTGlyphInfoGetCharacterCollection(_ glyphInfo: CTGlyphInfo) -> CTCharacterCollection
```

## Parameters

- `glyphInfo`: The glyph info from which to get the character collection. May not be `NULL`.

## Return Value

The character collection of the given glyph info object.

## Discussion

If the glyph info object was created with a glyph name or a glyph index, its character collection is [`kCTIdentityMappingCharacterCollection`](ctcharactercollection/kctidentitymappingcharactercollection.md).

## See Also

### Getting GlyphInfo Data

- [`CTGlyphInfoGetGlyphName(_:)`](ctglyphinfogetglyphname(__)~610c91.md) — Retrieves the glyph name for a glyph info object, if that object exists.
- [`CTGlyphInfoGetCharacterIdentifier(_:)`](ctglyphinfogetcharacteridentifier(__)~dffc10.md) — Gets the character identifier for a glyph info object.
- [`CTGlyphInfoGetGlyph(_:)`](ctglyphinfogetglyph(__)~207bc4.md) — Retrieves the glyph for a glyph info, if that object exists.
