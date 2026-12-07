---
title: "getGlyphWithGlyphName(name:)"
path: /documentation/coregraphics/cgfont/getglyphwithglyphname(name:)
url: https://developer.apple.com/documentation/coregraphics/cgfont/getglyphwithglyphname(name:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# getGlyphWithGlyphName(name:)

*Instance Method*

Returns the glyph for the glyph name associated with the specified font object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func getGlyphWithGlyphName(name: CFString) -> CGGlyph
```

## Parameters

- `name`: The name of the desired glyph.

## Return Value

The named glyph, or `0` if the named glyph isn’t associated with the font.

## See Also

### Working with Glyphs

- [`numberOfGlyphs`](numberofglyphs.md) — Returns the number of glyphs in a font.
- [`name(for:)`](name(for_)~286ef6.md) — Returns the glyph name of the specified glyph in the specified font.
- [`getGlyphBBoxes(glyphs:count:bboxes:)`](getglyphbboxes(glyphs_count_bboxes_)~ae95d4.md) — Get the bounding box of each glyph in an array.
- [`getGlyphAdvances(glyphs:count:advances:)`](getglyphadvances(glyphs_count_advances_)~c437d6.md) — Gets the advance width of each glyph in the provided array.
- [`CGGlyph`](../cgglyph.md) — An index into the internal glyph table of a font.
- [`kCGGlyphMax`](../kcgglyphmax.md) — The maximum allowed value of a [`CGGlyph`](../cgglyph.md).
- [`CGFontIndex`](../cgfontindex.md) — An index into a font table.
- [`kCGFontIndexMax`](../kcgfontindexmax.md) — The maximum allowed value of a [`CGFontIndex`](../cgfontindex.md).
- [`kCGFontIndexInvalid`](../kcgfontindexinvalid.md) — An invalid font index (a value which never represents a valid glyph).
