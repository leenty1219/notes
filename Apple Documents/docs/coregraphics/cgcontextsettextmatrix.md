---
title: "CGContextSetTextMatrix"
path: /documentation/coregraphics/cgcontextsettextmatrix
url: https://developer.apple.com/documentation/coregraphics/cgcontextsettextmatrix
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGContextSetTextMatrix

*Function*

Sets the current text matrix.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern void CGContextSetTextMatrix(CGContextRef c, CGAffineTransform t);
```

## Parameters

- `c`: A graphics context.
- `t`: The text matrix to set.

## Discussion

The text matrix specifies the transform from text space to user space. To produce the final text rendering matrix that is used to actually draw the text on the page, Core Graphics concatenates the text matrix with the current transformation matrix and other parameters from the graphics state.

Note that the text matrix is *not* a part of the graphics state—saving or restoring the graphics state has no effect on the text matrix. The text matrix is an attribute of the graphics context, not of the current font.

## See Also

### Drawing Text

- [`textMatrix`](cgcontext/textmatrix.md) — Returns the current text matrix.
- [`CGContextSetTextPosition`](cgcontextsettextposition.md) — Sets the location at which text is drawn.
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
