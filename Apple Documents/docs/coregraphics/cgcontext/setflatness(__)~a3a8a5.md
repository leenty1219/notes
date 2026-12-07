---
title: "setFlatness(_:)"
path: /documentation/coregraphics/cgcontext/setflatness(_:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/setflatness(_:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setFlatness(_:)

*Instance Method*

Sets the accuracy of curved paths in a graphics context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func setFlatness(_ flatness: CGFloat)
```

## Parameters

- `flatness`: The largest permissible distance, measured in device pixels, between a point on the true curve and a point on the approximated curve.

## Discussion

This function controls how accurately curved paths are rendered. Setting the flatness value to less than `1.0` renders highly accurate curves, but lengthens rendering times.

In most cases, you should not change the flatness value. Customizing the flatness value for the capabilities of a particular output device impairs the ability of your application to render to other devices.

## See Also

### Setting Path Drawing Options

- [`setAllowsAntialiasing(_:)`](setallowsantialiasing(__)~318633.md) — Sets whether or not to allow antialiasing for a graphics context.
- [`setLineCap(_:)`](setlinecap(__)~e555ee.md) — Sets the style for the endpoints of lines drawn in a graphics context.
- [`setLineDash(phase:lengths:)`](setlinedash(phase_lengths_)~41c0eb.md) — Sets the pattern for drawing dashed lines.
- [`setLineJoin(_:)`](setlinejoin(__)~79315a.md) — Sets the style for the joins of connected lines in a graphics context.
- [`setLineWidth(_:)`](setlinewidth(__)~f0ba5f.md) — Sets the line width for a graphics context.
- [`setMiterLimit(_:)`](setmiterlimit(__)~ef038d.md) — Sets the miter limit for the joins of connected lines in a graphics context.
- [`setPatternPhase(_:)`](setpatternphase(__)~53259e.md) — Sets the pattern phase of a context.
- [`setFillPattern(_:colorComponents:)`](setfillpattern(__colorcomponents_)~47533a.md) — Sets the fill pattern in the specified graphics context.
- [`setShouldAntialias(_:)`](setshouldantialias(__)~617ce1.md) — Sets antialiasing on or off for a graphics context.
