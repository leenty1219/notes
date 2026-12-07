---
title: "CTFontGetBoundingBox(_:)"
path: /documentation/coretext/ctfontgetboundingbox(_:)
url: https://developer.apple.com/documentation/coretext/ctfontgetboundingbox(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTFontGetBoundingBox(_:)

*Function*

Returns the scaled bounding box of the given font.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTFontGetBoundingBox(_ font: CTFont) -> CGRect
```

## Parameters

- `font`: The font reference.

## Return Value

The design bounding box of the font, which is the rectangle defined by `xMin`, `yMin`, `xMax`, and `yMax` values for the font. Returns [`CGRectNull`](../coregraphics/cgrectnull.md) on error.

## See Also

### Getting Font Metrics

- [`CTFontGetAscent(_:)`](ctfontgetascent(__)~04588d.md) — Returns the scaled font-ascent metric of the given font.
- [`CTFontGetDescent(_:)`](ctfontgetdescent(__)~bd22f3.md) — Returns the scaled font-descent metric of the given font.
- [`CTFontGetLeading(_:)`](ctfontgetleading(__)~23f04e.md) — Returns the scaled font-leading metric of the given font.
- [`CTFontGetUnitsPerEm(_:)`](ctfontgetunitsperem(__)~16c71c.md) — Returns the units-per-em metric of the given font.
- [`CTFontGetGlyphCount(_:)`](ctfontgetglyphcount(__)~75f646.md) — Returns the number of glyphs of the given font.
- [`CTFontGetUnderlinePosition(_:)`](ctfontgetunderlineposition(__)~f300ff.md) — Returns the scaled underline position of the given font.
- [`CTFontGetUnderlineThickness(_:)`](ctfontgetunderlinethickness(__)~a0feca.md) — Returns the scaled underline-thickness metric of the given font.
- [`CTFontGetSlantAngle(_:)`](ctfontgetslantangle(__)~25fd17.md) — Returns the slant angle of the given font.
- [`CTFontGetCapHeight(_:)`](ctfontgetcapheight(__)~62519f.md) — Returns the cap-height metric of the given font.
- [`CTFontGetXHeight(_:)`](ctfontgetxheight(__)~23cece.md) — Returns the x-height metric of the given font.
