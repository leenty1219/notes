---
title: "showTextAtPoint(x:y:string:length:)"
path: /documentation/coregraphics/cgcontext/showtextatpoint(x:y:string:length:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/showtextatpoint(x:y:string:length:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# showTextAtPoint(x:y:string:length:)

*Instance Method*

Displays a character string at a position you specify.

**Availability:** iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func showTextAtPoint(x: CGFloat, y: CGFloat, string: UnsafePointer<CChar>, length: Int)
```

## Parameters

- `x`: A value for the x-coordinate (in user space) at which to display the text.
- `y`: A value for the y-coordinate (in user space) at which to display the text.
- `string`: An array of characters to draw.
- `length`: The length of the array specified in the `string` parameter.

## Discussion

Core Graphics uses font data provided by the system to map each byte of the array through the encoding vector of the current font to obtain the glyph to display. Note that the font must have been set using [`selectFont(name:size:textEncoding:)`](selectfont(name_size_textencoding_)~b769b4.md). Don’t use `CGContextShowTextAtPoint` in conjunction with [`setFont(_:)`](setfont(__)~e793cc.md).

## See Also

### Related Documentation

- [`showGlyphsAtPoint(x:y:glyphs:count:)`](showglyphsatpoint(x_y_glyphs_count_)~cdd71c.md) — Displays an array of glyphs at a position you specify. *(deprecated)*
- [`showGlyphs(g:count:)`](showglyphs(g_count_)~7b5309.md) — Displays an array of glyphs at the current text position. *(deprecated)*
- [`showGlyphsWithAdvances(glyphs:advances:count:)`](showglyphswithadvances(glyphs_advances_count_)~8bf0af.md) — Draws an array of glyphs with varying offsets. *(deprecated)*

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
- [`setShouldSubpixelQuantizeFonts(_:)`](setshouldsubpixelquantizefonts(__)~6f86a2.md) — Enables or disables subpixel quantization in a graphics context.
- [`showGlyphs(g:count:)`](showglyphs(g_count_)~7b5309.md) — Displays an array of glyphs at the current text position. *(deprecated)*
- [`showGlyphs(_:at:)`](showglyphs(__at_)~1d822a.md) — Draws a set of glyphs at a set of corresponding positions.
