---
title: "setLineJoin(_:)"
path: /documentation/coregraphics/cgcontext/setlinejoin(_:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/setlinejoin(_:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setLineJoin(_:)

*Instance Method*

Sets the style for the joins of connected lines in a graphics context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func setLineJoin(_ join: CGLineJoin)
```

## Parameters

- `join`: A line join value—[`CGLineJoin.miter`](../cglinejoin/miter.md) (the default), [`CGLineJoin.round`](../cglinejoin/round.md), or [`CGLineJoin.bevel`](../cglinejoin/bevel.md). See [`CGPath`](../cgpath.md).

## See Also

### Setting Path Drawing Options

- [`setAllowsAntialiasing(_:)`](setallowsantialiasing(__)~318633.md) — Sets whether or not to allow antialiasing for a graphics context.
- [`setFlatness(_:)`](setflatness(__)~a3a8a5.md) — Sets the accuracy of curved paths in a graphics context.
- [`setLineCap(_:)`](setlinecap(__)~e555ee.md) — Sets the style for the endpoints of lines drawn in a graphics context.
- [`setLineDash(phase:lengths:)`](setlinedash(phase_lengths_)~41c0eb.md) — Sets the pattern for drawing dashed lines.
- [`setLineWidth(_:)`](setlinewidth(__)~f0ba5f.md) — Sets the line width for a graphics context.
- [`setMiterLimit(_:)`](setmiterlimit(__)~ef038d.md) — Sets the miter limit for the joins of connected lines in a graphics context.
- [`setPatternPhase(_:)`](setpatternphase(__)~53259e.md) — Sets the pattern phase of a context.
- [`setFillPattern(_:colorComponents:)`](setfillpattern(__colorcomponents_)~47533a.md) — Sets the fill pattern in the specified graphics context.
- [`setShouldAntialias(_:)`](setshouldantialias(__)~617ce1.md) — Sets antialiasing on or off for a graphics context.
