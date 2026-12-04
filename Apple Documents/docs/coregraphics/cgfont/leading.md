---
title: "leading"
path: /documentation/coregraphics/cgfont/leading
url: https://developer.apple.com/documentation/coregraphics/cgfont/leading
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# leading

*Instance Property*

Returns the leading of a font.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var leading: Int32 { get }
```

## Discussion

The leading is the spacing between consecutive lines of text in a font. The value is specified in glyph space units.

## See Also

### Examining Font Metrics

- [`ascent`](ascent.md) — Returns the ascent of a font.
- [`capHeight`](capheight.md) — Returns the cap height of a font.
- [`descent`](descent.md) — Returns the descent of a font.
- [`fontBBox`](fontbbox.md) — Returns the bounding box of a font.
- [`italicAngle`](italicangle.md) — Returns the italic angle of a font.
- [`stemV`](stemv.md) — Returns the thickness of the dominant vertical stems of glyphs in a font.
- [`unitsPerEm`](unitsperem.md) — Returns the number of glyph space units per em for the provided font.
- [`xHeight`](xheight.md) — Returns the x-height of a font.
