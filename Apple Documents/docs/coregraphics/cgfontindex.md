---
title: "CGFontIndex"
path: /documentation/coregraphics/cgfontindex
url: https://developer.apple.com/documentation/coregraphics/cgfontindex
kind: typealias
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGFontIndex

*Type Alias*

An index into a font table.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CGFontIndex = UInt16
```

## Discussion

This integer type provides an additional way to specify a glyph identifier. [`CGFontIndex`](cgfontindex.md) is equivalent to [`CGGlyph`](cgglyph.md), and you can use constants of either type interchangeably.

## See Also

### Working with Glyphs

- [`numberOfGlyphs`](cgfont/numberofglyphs.md) — Returns the number of glyphs in a font.
- [`name(for:)`](cgfont/name(for_)~286ef6.md) — Returns the glyph name of the specified glyph in the specified font.
- [`getGlyphWithGlyphName(name:)`](cgfont/getglyphwithglyphname(name_)~892a41.md) — Returns the glyph for the glyph name associated with the specified font object.
- [`getGlyphBBoxes(glyphs:count:bboxes:)`](cgfont/getglyphbboxes(glyphs_count_bboxes_)~ae95d4.md) — Get the bounding box of each glyph in an array.
- [`getGlyphAdvances(glyphs:count:advances:)`](cgfont/getglyphadvances(glyphs_count_advances_)~c437d6.md) — Gets the advance width of each glyph in the provided array.
- [`CGGlyph`](cgglyph.md) — An index into the internal glyph table of a font.
- [`kCGGlyphMax`](kcgglyphmax.md) — The maximum allowed value of a [`CGGlyph`](cgglyph.md).
- [`kCGFontIndexMax`](kcgfontindexmax.md) — The maximum allowed value of a [`CGFontIndex`](cgfontindex.md).
- [`kCGFontIndexInvalid`](kcgfontindexinvalid.md) — An invalid font index (a value which never represents a valid glyph).
