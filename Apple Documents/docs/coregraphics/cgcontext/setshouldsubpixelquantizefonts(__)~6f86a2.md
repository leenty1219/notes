---
title: "setShouldSubpixelQuantizeFonts(_:)"
path: /documentation/coregraphics/cgcontext/setshouldsubpixelquantizefonts(_:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/setshouldsubpixelquantizefonts(_:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setShouldSubpixelQuantizeFonts(_:)

*Instance Method*

Enables or disables subpixel quantization in a graphics context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func setShouldSubpixelQuantizeFonts(_ shouldSubpixelQuantizeFonts: Bool)
```

## Parameters

- `shouldSubpixelQuantizeFonts`: A Boolean value that specifies whether to enable subpixel quantization.

## Discussion

When enabled, the graphics context may quantize the subpixel positions of glyphs.

This parameter is part of the graphics state.

## See Also

### Drawing Text

- [`textMatrix`](textmatrix.md) — Returns the current text matrix.
- [`textPosition`](textposition.md)
- [`selectFont(name:size:textEncoding:)`](selectfont(name_size_textencoding_)~b769b4.md) — Sets the font and font size in a graphics context. *(deprecated)*
- [`setCharacterSpacing(_:)`](setcharacterspacing(__)~754f68.md) — Sets the current character spacing.
- [`setFont(_:)`](setfont(__)~e793cc.md) — Sets the platform font in a graphics context.
- [`setFontSize(_:)`](setfontsize(__)~1b5224.md) — Sets the current font size.
- [`setTextDrawingMode(_:)`](settextdrawingmode(__)~4c4ffc.md) — Sets the current text drawing mode.
- [`setAllowsFontSmoothing(_:)`](setallowsfontsmoothing(__)~0a4c80.md) — Sets whether or not to allow font smoothing for a graphics context.
- [`setAllowsFontSubpixelPositioning(_:)`](setallowsfontsubpixelpositioning(__)~f63660.md) — Sets whether or not to allow subpixel positioning for a graphics context.
- [`setAllowsFontSubpixelQuantization(_:)`](setallowsfontsubpixelquantization(__)~fb6006.md) — Sets whether or not to allow subpixel quantization for a graphics context.
- [`setShouldSmoothFonts(_:)`](setshouldsmoothfonts(__)~a09bfa.md) — Enables or disables font smoothing in a graphics context.
- [`setShouldSubpixelPositionFonts(_:)`](setshouldsubpixelpositionfonts(__)~6fb908.md) — Enables or disables subpixel positioning in a graphics context.
- [`showGlyphs(g:count:)`](showglyphs(g_count_)~7b5309.md) — Displays an array of glyphs at the current text position. *(deprecated)*
- [`showGlyphs(_:at:)`](showglyphs(__at_)~1d822a.md) — Draws a set of glyphs at a set of corresponding positions.
- [`showGlyphsAtPoint(x:y:glyphs:count:)`](showglyphsatpoint(x_y_glyphs_count_)~cdd71c.md) — Displays an array of glyphs at a position you specify. *(deprecated)*
