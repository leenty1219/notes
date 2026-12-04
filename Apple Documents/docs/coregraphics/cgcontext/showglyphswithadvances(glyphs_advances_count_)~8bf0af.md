---
title: "showGlyphsWithAdvances(glyphs:advances:count:)"
path: /documentation/coregraphics/cgcontext/showglyphswithadvances(glyphs:advances:count:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/showglyphswithadvances(glyphs:advances:count:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# showGlyphsWithAdvances(glyphs:advances:count:)

*Instance Method*

Draws an array of glyphs with varying offsets.

**Availability:** iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func showGlyphsWithAdvances(glyphs: UnsafePointer<CGGlyph>?, advances: UnsafePointer<CGSize>?, count: Int)
```

## Parameters

- `glyphs`: An array of glyphs.
- `advances`: An array of offset values associated with each glyph in the array. Each value specifies the offset from the previous glyph’s origin to the origin of the corresponding glyph. Offsets are specified in user space.
- `count`: The number of glyphs in the specified array.

## Discussion

This function draws an array of glyphs at the current point specified by the text matrix.

## See Also

### Related Documentation

- [`showText(string:length:)`](showtext(string_length_)~c52948.md) — Displays a character array at the current text position, a point specified by the current text matrix. *(deprecated)*
- [`showTextAtPoint(x:y:string:length:)`](showtextatpoint(x_y_string_length_)~9eb5fa.md) — Displays a character string at a position you specify. *(deprecated)*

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
