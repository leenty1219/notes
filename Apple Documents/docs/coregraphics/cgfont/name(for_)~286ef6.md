---
title: "name(for:)"
path: /documentation/coregraphics/cgfont/name(for:)
url: https://developer.apple.com/documentation/coregraphics/cgfont/name(for:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# name(for:)

*Instance Method*

Returns the glyph name of the specified glyph in the specified font.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func name(for glyph: CGGlyph) -> CFString?
```

## Parameters

- `glyph`: The glyph whose name is desired.

## Return Value

The name of the specified glyph, or `nil` if the glyph isn’t associated with the font object.

## See Also

### Working with Glyphs

- [`numberOfGlyphs`](numberofglyphs.md) — Returns the number of glyphs in a font.
- [`getGlyphWithGlyphName(name:)`](getglyphwithglyphname(name_)~892a41.md) — Returns the glyph for the glyph name associated with the specified font object.
- [`getGlyphBBoxes(glyphs:count:bboxes:)`](getglyphbboxes(glyphs_count_bboxes_)~ae95d4.md) — Get the bounding box of each glyph in an array.
- [`getGlyphAdvances(glyphs:count:advances:)`](getglyphadvances(glyphs_count_advances_)~c437d6.md) — Gets the advance width of each glyph in the provided array.
- [`CGGlyph`](../cgglyph.md) — An index into the internal glyph table of a font.
- [`kCGGlyphMax`](../kcgglyphmax.md) — The maximum allowed value of a [`CGGlyph`](../cgglyph.md).
- [`CGFontIndex`](../cgfontindex.md) — An index into a font table.
- [`kCGFontIndexMax`](../kcgfontindexmax.md) — The maximum allowed value of a [`CGFontIndex`](../cgfontindex.md).
- [`kCGFontIndexInvalid`](../kcgfontindexinvalid.md) — An invalid font index (a value which never represents a valid glyph).
