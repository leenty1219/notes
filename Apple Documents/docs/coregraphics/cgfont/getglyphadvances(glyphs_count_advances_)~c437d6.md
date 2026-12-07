---
title: "getGlyphAdvances(glyphs:count:advances:)"
path: /documentation/coregraphics/cgfont/getglyphadvances(glyphs:count:advances:)
url: https://developer.apple.com/documentation/coregraphics/cgfont/getglyphadvances(glyphs:count:advances:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# getGlyphAdvances(glyphs:count:advances:)

*Instance Method*

Gets the advance width of each glyph in the provided array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func getGlyphAdvances(glyphs: UnsafePointer<CGGlyph>, count: Int, advances: UnsafeMutablePointer<Int32>) -> Bool
```

## Parameters

- `glyphs`: An array of glyphs.
- `count`: The number of glyphs in the array.
- `advances`: On output, an array of advance widths for the provided glyphs.

## Return Value

[`true`](../../swift/true.md) unless the advance widths can’t be provided for some reason.

## See Also

### Working with Glyphs

- [`numberOfGlyphs`](numberofglyphs.md) — Returns the number of glyphs in a font.
- [`name(for:)`](name(for_)~286ef6.md) — Returns the glyph name of the specified glyph in the specified font.
- [`getGlyphWithGlyphName(name:)`](getglyphwithglyphname(name_)~892a41.md) — Returns the glyph for the glyph name associated with the specified font object.
- [`getGlyphBBoxes(glyphs:count:bboxes:)`](getglyphbboxes(glyphs_count_bboxes_)~ae95d4.md) — Get the bounding box of each glyph in an array.
- [`CGGlyph`](../cgglyph.md) — An index into the internal glyph table of a font.
- [`kCGGlyphMax`](../kcgglyphmax.md) — The maximum allowed value of a [`CGGlyph`](../cgglyph.md).
- [`CGFontIndex`](../cgfontindex.md) — An index into a font table.
- [`kCGFontIndexMax`](../kcgfontindexmax.md) — The maximum allowed value of a [`CGFontIndex`](../cgfontindex.md).
- [`kCGFontIndexInvalid`](../kcgfontindexinvalid.md) — An invalid font index (a value which never represents a valid glyph).
