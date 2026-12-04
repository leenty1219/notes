---
title: "CTFontGetVerticalTranslationsForGlyphs(_:_:_:_:)"
path: /documentation/coretext/ctfontgetverticaltranslationsforglyphs(_:_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontgetverticaltranslationsforglyphs(_:_:_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontGetVerticalTranslationsForGlyphs(_:_:_:_:)

*Function*

Calculates the offset from the default (horizontal) origin to the vertical origin for an array of glyphs.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontGetVerticalTranslationsForGlyphs(_ font: CTFont, _ glyphs: UnsafePointer<CGGlyph>, _ translations: UnsafeMutablePointer<CGSize>, _ count: CFIndex)
```

## Parameters

- `font`: The font reference.
- `glyphs`: An array of `count` number of glyphs.
- `translations`: On output, the computed origin offsets in an array of `count` number of [`CGSize`](../corefoundation/cgsize.md) objects.
- `count`: The capacity of the `glyphs` and `translations` buffers.

## See Also

### Getting Glyph Data

- [`CTFontCreatePathForGlyph(_:_:_:)`](ctfontcreatepathforglyph(______)~0f45ec.md) — Creates a path for the specified glyph.
- [`CTFontGetGlyphWithName(_:_:)`](ctfontgetglyphwithname(____)~6f3c66.md) — Returns the glyph for the specified name.
- [`CTFontGetBoundingRectsForGlyphs(_:_:_:_:_:)`](ctfontgetboundingrectsforglyphs(__________)~498578.md) — Calculates the bounding rects for an array of glyphs and returns the overall bounding rectangle for the glyph run.
- [`CTFontGetAdvancesForGlyphs(_:_:_:_:_:)`](ctfontgetadvancesforglyphs(__________)~15c4ef.md) — Calculates the advances for an array of glyphs and returns the summed advance.
- [`CTFontGetOpticalBoundsForGlyphs(_:_:_:_:_:)`](ctfontgetopticalboundsforglyphs(__________)~2ac5b7.md) — Calculates the optical bounds for an array of glyphs and returns the overall optical bounds for the run.
