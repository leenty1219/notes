---
title: "getGlyphBBoxes(glyphs:count:bboxes:)"
path: /documentation/coregraphics/cgfont/getglyphbboxes(glyphs:count:bboxes:)
url: https://developer.apple.com/documentation/coregraphics/cgfont/getglyphbboxes(glyphs:count:bboxes:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# getGlyphBBoxes(glyphs:count:bboxes:)

*Instance Method*

Get the bounding box of each glyph in an array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func getGlyphBBoxes(glyphs: UnsafePointer<CGGlyph>, count: Int, bboxes: UnsafeMutablePointer<CGRect>) -> Bool
```

## Parameters

- `glyphs`: A array of glyphs.
- `count`: The number of items in the `glyphs` array.
- `bboxes`: On return, the bounding boxes for each glyph.

## Return Value

`false` if bounding boxes can’t be retrieved for any reason; `true`  otherwise.

## See Also

### Working with Glyphs

- [`numberOfGlyphs`](numberofglyphs.md) — Returns the number of glyphs in a font.
- [`name(for:)`](name(for_)~286ef6.md) — Returns the glyph name of the specified glyph in the specified font.
- [`getGlyphWithGlyphName(name:)`](getglyphwithglyphname(name_)~892a41.md) — Returns the glyph for the glyph name associated with the specified font object.
- [`getGlyphAdvances(glyphs:count:advances:)`](getglyphadvances(glyphs_count_advances_)~c437d6.md) — Gets the advance width of each glyph in the provided array.
- [`CGGlyph`](../cgglyph.md) — An index into the internal glyph table of a font.
- [`kCGGlyphMax`](../kcgglyphmax.md) — The maximum allowed value of a [`CGGlyph`](../cgglyph.md).
- [`CGFontIndex`](../cgfontindex.md) — An index into a font table.
- [`kCGFontIndexMax`](../kcgfontindexmax.md) — The maximum allowed value of a [`CGFontIndex`](../cgfontindex.md).
- [`kCGFontIndexInvalid`](../kcgfontindexinvalid.md) — An invalid font index (a value which never represents a valid glyph).
