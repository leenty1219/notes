---
title: "setFillPattern(_:colorComponents:)"
path: /documentation/coregraphics/cgcontext/setfillpattern(_:colorcomponents:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/setfillpattern(_:colorcomponents:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setFillPattern(_:colorComponents:)

*Instance Method*

Sets the fill pattern in the specified graphics context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func setFillPattern(_ pattern: CGPattern, colorComponents components: UnsafePointer<CGFloat>)
```

## Parameters

- `pattern`: A fill pattern. The object is retained; upon return, you may safely release it.
- `components`: If the pattern is an uncolored (or a masking) pattern, pass an array of intensity values that specify the color to use when the pattern is painted. The number of array elements must equal the number of components in the base space of the fill pattern color space, plus an additional component for the alpha value.

  If the pattern is a colored pattern, pass an alpha value.

## Discussion

The current fill color space must be a pattern color space. Otherwise, the result of calling this function is undefined. If you want to set a fill color, not a pattern, use [`setFillColor(_:)`](setfillcolor(__)-8lhn8~a9ea39.md).

## See Also

### Setting Path Drawing Options

- [`setAllowsAntialiasing(_:)`](setallowsantialiasing(__)~318633.md) — Sets whether or not to allow antialiasing for a graphics context.
- [`setFlatness(_:)`](setflatness(__)~a3a8a5.md) — Sets the accuracy of curved paths in a graphics context.
- [`setLineCap(_:)`](setlinecap(__)~e555ee.md) — Sets the style for the endpoints of lines drawn in a graphics context.
- [`setLineDash(phase:lengths:)`](setlinedash(phase_lengths_)~41c0eb.md) — Sets the pattern for drawing dashed lines.
- [`setLineJoin(_:)`](setlinejoin(__)~79315a.md) — Sets the style for the joins of connected lines in a graphics context.
- [`setLineWidth(_:)`](setlinewidth(__)~f0ba5f.md) — Sets the line width for a graphics context.
- [`setMiterLimit(_:)`](setmiterlimit(__)~ef038d.md) — Sets the miter limit for the joins of connected lines in a graphics context.
- [`setPatternPhase(_:)`](setpatternphase(__)~53259e.md) — Sets the pattern phase of a context.
- [`setShouldAntialias(_:)`](setshouldantialias(__)~617ce1.md) — Sets antialiasing on or off for a graphics context.
