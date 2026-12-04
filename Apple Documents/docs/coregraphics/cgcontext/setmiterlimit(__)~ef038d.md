---
title: "setMiterLimit(_:)"
path: /documentation/coregraphics/cgcontext/setmiterlimit(_:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/setmiterlimit(_:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setMiterLimit(_:)

*Instance Method*

Sets the miter limit for the joins of connected lines in a graphics context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func setMiterLimit(_ limit: CGFloat)
```

## Parameters

- `limit`: The miter limit to use.

## Discussion

If the current line join style is set to [`CGLineJoin.miter`](../cglinejoin/miter.md), the miter limit determines whether the lines should be joined with a bevel instead of a miter. The length of the miter is divided by the line width. If the result is greater than the miter limit, the style is converted to a bevel.

## See Also

### Setting Path Drawing Options

- [`setAllowsAntialiasing(_:)`](setallowsantialiasing(__)~318633.md) — Sets whether or not to allow antialiasing for a graphics context.
- [`setFlatness(_:)`](setflatness(__)~a3a8a5.md) — Sets the accuracy of curved paths in a graphics context.
- [`setLineCap(_:)`](setlinecap(__)~e555ee.md) — Sets the style for the endpoints of lines drawn in a graphics context.
- [`setLineDash(phase:lengths:)`](setlinedash(phase_lengths_)~41c0eb.md) — Sets the pattern for drawing dashed lines.
- [`setLineJoin(_:)`](setlinejoin(__)~79315a.md) — Sets the style for the joins of connected lines in a graphics context.
- [`setLineWidth(_:)`](setlinewidth(__)~f0ba5f.md) — Sets the line width for a graphics context.
- [`setPatternPhase(_:)`](setpatternphase(__)~53259e.md) — Sets the pattern phase of a context.
- [`setFillPattern(_:colorComponents:)`](setfillpattern(__colorcomponents_)~47533a.md) — Sets the fill pattern in the specified graphics context.
- [`setShouldAntialias(_:)`](setshouldantialias(__)~617ce1.md) — Sets antialiasing on or off for a graphics context.
