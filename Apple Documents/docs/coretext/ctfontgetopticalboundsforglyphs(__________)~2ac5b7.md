---
title: "CTFontGetOpticalBoundsForGlyphs(_:_:_:_:_:)"
path: /documentation/coretext/ctfontgetopticalboundsforglyphs(_:_:_:_:_:)
url: https://developer.apple.com/documentation/coretext/ctfontgetopticalboundsforglyphs(_:_:_:_:_:)
kind: func
module: Core Text
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontGetOpticalBoundsForGlyphs(_:_:_:_:_:)

*Function*

Calculates the optical bounds for an array of glyphs and returns the overall optical bounds for the run.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontGetOpticalBoundsForGlyphs(_ font: CTFont, _ glyphs: UnsafePointer<CGGlyph>, _ boundingRects: UnsafeMutablePointer<CGRect>?, _ count: CFIndex, _ options: CFOptionFlags) -> CGRect
```

## Parameters

- `font`: The font reference.
- `glyphs`: An array of glyphs.
- `boundingRects`: An array of [`CGRect`](../corefoundation/cgrect.md)s to receive the computed glyph bounds. This parameter can be `NULL`, in which case the function only calculates the overall bounding rectangle.
- `count`: The capacity of the `glyphs` and `boundingRects` buffers.
- `options`: Reserved, set to zero.

## Return Value

This function returns the overall bounding rectangle for an array of glyphs. The `boundingRects` parameter returns the bounding rectangles of the individual glyphs. These rectangles are the design metrics from the font transformed in font space.

## Discussion

Fonts may specify the optical edges of glyphs that can be used to make the edges of lines of text line up in a more visually pleasing way. This function returns bounding rectangles that correspond to these specifications if the font provides them; otherwise, it returns typographic bounding rectangles, composed of the font’s ascender and descender and a glyph’s advance width.

## See Also

### Getting Glyph Data

- [`CTFontCreatePathForGlyph(_:_:_:)`](ctfontcreatepathforglyph(______)~0f45ec.md) — Creates a path for the specified glyph.
- [`CTFontGetGlyphWithName(_:_:)`](ctfontgetglyphwithname(____)~6f3c66.md) — Returns the glyph for the specified name.
- [`CTFontGetBoundingRectsForGlyphs(_:_:_:_:_:)`](ctfontgetboundingrectsforglyphs(__________)~498578.md) — Calculates the bounding rects for an array of glyphs and returns the overall bounding rectangle for the glyph run.
- [`CTFontGetAdvancesForGlyphs(_:_:_:_:_:)`](ctfontgetadvancesforglyphs(__________)~15c4ef.md) — Calculates the advances for an array of glyphs and returns the summed advance.
- [`CTFontGetVerticalTranslationsForGlyphs(_:_:_:_:)`](ctfontgetverticaltranslationsforglyphs(________)~7d7bf1.md) — Calculates the offset from the default (horizontal) origin to the vertical origin for an array of glyphs.
