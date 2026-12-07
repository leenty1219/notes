---
title: "setAllowsAntialiasing(_:)"
path: /documentation/coregraphics/cgcontext/setallowsantialiasing(_:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/setallowsantialiasing(_:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setAllowsAntialiasing(_:)

*Instance Method*

Sets whether or not to allow antialiasing for a graphics context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func setAllowsAntialiasing(_ allowsAntialiasing: Bool)
```

## Parameters

- `allowsAntialiasing`: A Boolean value that specifies whether or not to allow antialiasing. Pass `true` to allow antialiasing; `false` otherwise. This parameter is not part of the graphics state.

## Discussion

Core Graphics performs antialiasing for a graphics context if both the `allowsAntialiasing` parameter and the graphics state parameter `shouldAntialias` are `true`.

This parameter is not part of the graphics state.

## See Also

### Setting Path Drawing Options

- [`setFlatness(_:)`](setflatness(__)~a3a8a5.md) — Sets the accuracy of curved paths in a graphics context.
- [`setLineCap(_:)`](setlinecap(__)~e555ee.md) — Sets the style for the endpoints of lines drawn in a graphics context.
- [`setLineDash(phase:lengths:)`](setlinedash(phase_lengths_)~41c0eb.md) — Sets the pattern for drawing dashed lines.
- [`setLineJoin(_:)`](setlinejoin(__)~79315a.md) — Sets the style for the joins of connected lines in a graphics context.
- [`setLineWidth(_:)`](setlinewidth(__)~f0ba5f.md) — Sets the line width for a graphics context.
- [`setMiterLimit(_:)`](setmiterlimit(__)~ef038d.md) — Sets the miter limit for the joins of connected lines in a graphics context.
- [`setPatternPhase(_:)`](setpatternphase(__)~53259e.md) — Sets the pattern phase of a context.
- [`setFillPattern(_:colorComponents:)`](setfillpattern(__colorcomponents_)~47533a.md) — Sets the fill pattern in the specified graphics context.
- [`setShouldAntialias(_:)`](setshouldantialias(__)~617ce1.md) — Sets antialiasing on or off for a graphics context.
