---
title: "CTFontCreatePathForGlyph(_:_:_:)"
path: /documentation/coretext/ctfontcreatepathforglyph(_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontcreatepathforglyph(_:_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontCreatePathForGlyph(_:_:_:)

*Function*

Creates a path for the specified glyph.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontCreatePathForGlyph(_ font: CTFont, _ glyph: CGGlyph, _ matrix: UnsafePointer<CGAffineTransform>?) -> CGPath?
```

## Parameters

- `font`: The font reference.
- `glyph`: The glyph.
- `matrix`: An affine transform applied to the path. Can be `NULL`. If `NULL`, [`CGAffineTransformIdentity`](../coregraphics/cgaffinetransformidentity.md) is used.

## Return Value

A CGPath object containing the glyph outlines, `NULL` on error. Must be released by caller.

## Discussion

Creates a path from the outlines of the glyph for the specified font. The path reflects the font point size, matrix, and transform parameter, applied in that order. The transform parameter is most commonly be used to provide a translation to the desired glyph origin.

## See Also

### Getting Glyph Data

- [`CTFontGetGlyphWithName(_:_:)`](ctfontgetglyphwithname(____)~6f3c66.md) — Returns the glyph for the specified name.
- [`CTFontGetBoundingRectsForGlyphs(_:_:_:_:_:)`](ctfontgetboundingrectsforglyphs(__________)~498578.md) — Calculates the bounding rects for an array of glyphs and returns the overall bounding rectangle for the glyph run.
- [`CTFontGetAdvancesForGlyphs(_:_:_:_:_:)`](ctfontgetadvancesforglyphs(__________)~15c4ef.md) — Calculates the advances for an array of glyphs and returns the summed advance.
- [`CTFontGetOpticalBoundsForGlyphs(_:_:_:_:_:)`](ctfontgetopticalboundsforglyphs(__________)~2ac5b7.md) — Calculates the optical bounds for an array of glyphs and returns the overall optical bounds for the run.
- [`CTFontGetVerticalTranslationsForGlyphs(_:_:_:_:)`](ctfontgetverticaltranslationsforglyphs(________)~7d7bf1.md) — Calculates the offset from the default (horizontal) origin to the vertical origin for an array of glyphs.
