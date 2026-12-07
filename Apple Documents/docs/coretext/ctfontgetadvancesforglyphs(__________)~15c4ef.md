---
title: "CTFontGetAdvancesForGlyphs(_:_:_:_:_:)"
path: /documentation/coretext/ctfontgetadvancesforglyphs(_:_:_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontgetadvancesforglyphs(_:_:_:_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontGetAdvancesForGlyphs(_:_:_:_:_:)

*Function*

Calculates the advances for an array of glyphs and returns the summed advance.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontGetAdvancesForGlyphs(_ font: CTFont, _ orientation: CTFontOrientation, _ glyphs: UnsafePointer<CGGlyph>, _ advances: UnsafeMutablePointer<CGSize>?, _ count: CFIndex) -> Double
```

## Parameters

- `font`: The font reference.
- `orientation`: The intended drawing orientation of the glyphs. Used to determined which glyph metrics to return.
- `glyphs`: An array of `count` number of glyphs.
- `advances`: An array of `count` number of [`CGSize`](../corefoundation/cgsize.md) objects to receive the computed glyph advances. If `NULL`, only the overall advance is calculated.
- `count`: The capacity of the `glyphs` and `advances` buffers.

## Return Value

The summed glyph advance of an array of glyphs.

## Discussion

Individual glyph advances are passed back via the `advances` parameter. These are the ideal metrics for each glyph scaled and transformed in font space.

## See Also

### Getting Glyph Data

- [`CTFontCreatePathForGlyph(_:_:_:)`](ctfontcreatepathforglyph(______)~0f45ec.md) — Creates a path for the specified glyph.
- [`CTFontGetGlyphWithName(_:_:)`](ctfontgetglyphwithname(____)~6f3c66.md) — Returns the glyph for the specified name.
- [`CTFontGetBoundingRectsForGlyphs(_:_:_:_:_:)`](ctfontgetboundingrectsforglyphs(__________)~498578.md) — Calculates the bounding rects for an array of glyphs and returns the overall bounding rectangle for the glyph run.
- [`CTFontGetOpticalBoundsForGlyphs(_:_:_:_:_:)`](ctfontgetopticalboundsforglyphs(__________)~2ac5b7.md) — Calculates the optical bounds for an array of glyphs and returns the overall optical bounds for the run.
- [`CTFontGetVerticalTranslationsForGlyphs(_:_:_:_:)`](ctfontgetverticaltranslationsforglyphs(________)~7d7bf1.md) — Calculates the offset from the default (horizontal) origin to the vertical origin for an array of glyphs.
