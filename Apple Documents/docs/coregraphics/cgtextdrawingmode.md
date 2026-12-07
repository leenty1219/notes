---
title: "CGTextDrawingMode"
path: /documentation/coregraphics/cgtextdrawingmode
url: https://developer.apple.com/documentation/coregraphics/cgtextdrawingmode
kind: enum
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGTextDrawingMode

*Enumeration*

Modes for rendering text.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CGTextDrawingMode
```

## Overview

You provide a text drawing mode constant to the function [`setTextDrawingMode(_:)`](cgcontext/settextdrawingmode(__)~4c4ffc.md) to set the current text drawing mode for a graphics context. Text drawing modes determine how Core Graphics renders individual glyphs onscreen. For example, you can set a text drawing mode to draw text filled in or outlined (stroked) or both. You can also create special effects with the text clipping drawing modes, such as clipping an image to a glyph shape.

## Topics

### Constants

- [`CGTextDrawingMode.fill`](cgtextdrawingmode/fill.md) — Perform a fill operation on the text.
- [`CGTextDrawingMode.stroke`](cgtextdrawingmode/stroke.md) — Perform a stroke operation on the text.
- [`CGTextDrawingMode.fillStroke`](cgtextdrawingmode/fillstroke.md) — Perform fill, then stroke operations on the text.
- [`CGTextDrawingMode.invisible`](cgtextdrawingmode/invisible.md) — Do not draw the text, but do update the text position.
- [`CGTextDrawingMode.fillClip`](cgtextdrawingmode/fillclip.md) — Perform a fill operation, then intersect the text with the current clipping path.
- [`CGTextDrawingMode.strokeClip`](cgtextdrawingmode/strokeclip.md) — Perform a stroke operation, then intersect the text with the current clipping path.
- [`CGTextDrawingMode.fillStrokeClip`](cgtextdrawingmode/fillstrokeclip.md) — Perform fill then stroke operations, then intersect the text with the current clipping path.
- [`CGTextDrawingMode.clip`](cgtextdrawingmode/clip.md) — Specifies to intersect the text with the current clipping path. This mode does not paint the text.

### Initializers

- [`init(rawValue:)`](cgtextdrawingmode/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Drawing Text

- [`textMatrix`](cgcontext/textmatrix.md) — Returns the current text matrix.
- [`textPosition`](cgcontext/textposition.md)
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
- [`showGlyphs(_:at:)`](cgcontext/showglyphs(__at_)~1d822a.md) — Draws a set of glyphs at a set of corresponding positions.
