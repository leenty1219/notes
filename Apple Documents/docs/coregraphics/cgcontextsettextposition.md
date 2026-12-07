---
title: "CGContextSetTextPosition"
path: /documentation/coregraphics/cgcontextsettextposition
url: https://developer.apple.com/documentation/coregraphics/cgcontextsettextposition
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGContextSetTextPosition

*Function*

Sets the location at which text is drawn.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern void CGContextSetTextPosition(CGContextRef c, CGFloat x, CGFloat y);
```

## Parameters

- `c`: A graphics context.
- `x`: A value for the x-coordinate at which to draw the text, in user space coordinates.
- `y`: A value for the y-coordinate at which to draw the text, in user space coordinates.

## See Also

### Drawing Text

- [`textMatrix`](cgcontext/textmatrix.md) — Returns the current text matrix.
- [`CGContextSetTextMatrix`](cgcontextsettextmatrix.md) — Sets the current text matrix.
- [`CGContextGetTextPosition`](cgcontextgettextposition.md)
- [`selectFont(name:size:textEncoding:)`](cgcontext/selectfont(name_size_textencoding_)~b769b4.md) — Sets the font and font size in a graphics context. *(deprecated)*
- [`setCharacterSpacing(_:)`](cgcontext/setcharacterspacing(__)~754f68.md) — Sets the current character spacing.
- [`setFont(_:)`](cgcontext/setfont(__)~e793cc.md) — Sets the platform font in a graphics context.
- [`setFontSize(_:)`](cgcontext/setfontsize(__)~1b5224.md) — Sets the current font size.
- [`setTextDrawingMode(_:)`](cgcontext/settextdrawingmode(__)~4c4ffc.md) — Sets the current text drawing mode.
- [`setAllowsFontSmoothing(_:)`](cgcontext/setallowsfontsmoothing(__)~0a4c80.md) — Sets whether or not to allow font smoothing for a graphics context.
- [`setAllowsFontSubpixelPositioning(_:)`](cgcontext/setallowsfontsubpixelpositioning(__)~f63660.md) — Sets whether or not to allow subpixel positioning for a graphics context.
- [`setAllowsFontSubpixelQuantization(_:)`](cgcontext/setallowsfontsubpixelquantization(__)~fb6006.md) — Sets whether or not to allow subpixel quantization for a graphics context.
- [`setShouldSmoothFonts(_:)`](cgcontext/setshouldsmoothfonts(__)~a09bfa.md) — Enables or disables font smoothing in a graphics context.
- [`setShouldSubpixelPositionFonts(_:)`](cgcontext/setshouldsubpixelpositionfonts(__)~6fb908.md) — Enables or disables subpixel positioning in a graphics context.
- [`setShouldSubpixelQuantizeFonts(_:)`](cgcontext/setshouldsubpixelquantizefonts(__)~6f86a2.md) — Enables or disables subpixel quantization in a graphics context.
- [`showGlyphs(g:count:)`](cgcontext/showglyphs(g_count_)~7b5309.md) — Displays an array of glyphs at the current text position. *(deprecated)*
