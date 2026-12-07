---
title: "CTFontGetBoundingRectsForGlyphs(_:_:_:_:_:)"
path: /documentation/coretext/ctfontgetboundingrectsforglyphs(_:_:_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontgetboundingrectsforglyphs(_:_:_:_:_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontGetBoundingRectsForGlyphs(_:_:_:_:_:)

*Function*

Calculates the bounding rects for an array of glyphs and returns the overall bounding rectangle for the glyph run.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontGetBoundingRectsForGlyphs(_ font: CTFont, _ orientation: CTFontOrientation, _ glyphs: UnsafePointer<CGGlyph>, _ boundingRects: UnsafeMutablePointer<CGRect>?, _ count: CFIndex) -> CGRect
```

## Parameters

- `font`: The font reference.
- `orientation`: The intended drawing orientation of the glyphs. Used to determined which glyph metrics to return.
- `glyphs`: An array of `count` number of glyphs.
- `boundingRects`: On output, the computed glyph rectangles in an array of `count` number of [`CGRect`](../corefoundation/cgrect.md) objects. If `NULL`, only the overall bounding rectangle is calculated.
- `count`: The capacity of the `glyphs` and `boundingRects` buffers.

## Return Value

The overall bounding rectangle for an array or run of glyphs. Returns [`CGRectNull`](../coregraphics/cgrectnull.md) on error.

## Discussion

The bounding rectangles of the individual glyphs are returned through the `boundingRects` parameter. These are the design metrics from the font transformed in font space.

## See Also

### Getting Glyph Data

- [`CTFontCreatePathForGlyph(_:_:_:)`](ctfontcreatepathforglyph(______)~0f45ec.md) — Creates a path for the specified glyph.
- [`CTFontGetGlyphWithName(_:_:)`](ctfontgetglyphwithname(____)~6f3c66.md) — Returns the glyph for the specified name.
- [`CTFontGetAdvancesForGlyphs(_:_:_:_:_:)`](ctfontgetadvancesforglyphs(__________)~15c4ef.md) — Calculates the advances for an array of glyphs and returns the summed advance.
- [`CTFontGetOpticalBoundsForGlyphs(_:_:_:_:_:)`](ctfontgetopticalboundsforglyphs(__________)~2ac5b7.md) — Calculates the optical bounds for an array of glyphs and returns the overall optical bounds for the run.
- [`CTFontGetVerticalTranslationsForGlyphs(_:_:_:_:)`](ctfontgetverticaltranslationsforglyphs(________)~7d7bf1.md) — Calculates the offset from the default (horizontal) origin to the vertical origin for an array of glyphs.
