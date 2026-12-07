---
title: "ascent"
path: /documentation/coregraphics/cgfont/ascent
url: https://developer.apple.com/documentation/coregraphics/cgfont/ascent
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# ascent

*Instance Property*

Returns the ascent of a font.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var ascent: Int32 { get }
```

## Discussion

The ascent is the maximum distance above the baseline of glyphs in a font. The value is specified in glyph space  units.

## See Also

### Examining Font Metrics

- [`capHeight`](capheight.md) — Returns the cap height of a font.
- [`descent`](descent.md) — Returns the descent of a font.
- [`fontBBox`](fontbbox.md) — Returns the bounding box of a font.
- [`italicAngle`](italicangle.md) — Returns the italic angle of a font.
- [`leading`](leading.md) — Returns the leading of a font.
- [`stemV`](stemv.md) — Returns the thickness of the dominant vertical stems of glyphs in a font.
- [`unitsPerEm`](unitsperem.md) — Returns the number of glyph space units per em for the provided font.
- [`xHeight`](xheight.md) — Returns the x-height of a font.
