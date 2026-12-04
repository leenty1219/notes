---
title: "CGGlyph"
path: /documentation/coregraphics/cgglyph
url: https://developer.apple.com/documentation/coregraphics/cgglyph
kind: typealias
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGGlyph

*Type Alias*

An index into the internal glyph table of a font.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CGGlyph = CGFontIndex
```

## Discussion

When drawing text, you typically specify a sequence of characters. However, Core Graphics also allows you to use [`CGGlyph`](cgglyph.md) values to specify glyphs. In either case, Core Graphics renders the text using font data provided by the Apple Type Services (ATS) framework.

You provide [`CGGlyph`](cgglyph.md) values to the functions [`showGlyphs(g:count:)`](cgcontext/showglyphs(g_count_)~7b5309.md) and [`showGlyphsAtPoint(x:y:glyphs:count:)`](cgcontext/showglyphsatpoint(x_y_glyphs_count_)~cdd71c.md). These functions display an array of glyphs at the current text position or at a position you specify, respectively.

## See Also

### Working with Glyphs

- [`numberOfGlyphs`](cgfont/numberofglyphs.md) — Returns the number of glyphs in a font.
- [`name(for:)`](cgfont/name(for_)~286ef6.md) — Returns the glyph name of the specified glyph in the specified font.
- [`getGlyphWithGlyphName(name:)`](cgfont/getglyphwithglyphname(name_)~892a41.md) — Returns the glyph for the glyph name associated with the specified font object.
- [`getGlyphBBoxes(glyphs:count:bboxes:)`](cgfont/getglyphbboxes(glyphs_count_bboxes_)~ae95d4.md) — Get the bounding box of each glyph in an array.
- [`getGlyphAdvances(glyphs:count:advances:)`](cgfont/getglyphadvances(glyphs_count_advances_)~c437d6.md) — Gets the advance width of each glyph in the provided array.
- [`kCGGlyphMax`](kcgglyphmax.md) — The maximum allowed value of a [`CGGlyph`](cgglyph.md).
- [`CGFontIndex`](cgfontindex.md) — An index into a font table.
- [`kCGFontIndexMax`](kcgfontindexmax.md) — The maximum allowed value of a [`CGFontIndex`](cgfontindex.md).
- [`kCGFontIndexInvalid`](kcgfontindexinvalid.md) — An invalid font index (a value which never represents a valid glyph).
