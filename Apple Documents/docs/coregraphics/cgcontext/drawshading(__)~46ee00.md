---
title: "drawShading(_:)"
path: /documentation/coregraphics/cgcontext/drawshading(_:)
url: https://developer.apple.com/documentation/coregraphics/cgcontext/drawshading(_:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# drawShading(_:)

*Instance Method*

Fills the clipping path of a context with the specified shading.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func drawShading(_ shading: CGShading)
```

## Parameters

- `shading`: A shading object. The shading object is retained; upon return, you may safely release it.

## Discussion

The preferred way to draw gradients is to use a CGGradient object. See [`CGGradient`](../cggradient.md).

## See Also

### Related Documentation

- [`drawRadialGradient(_:startCenter:startRadius:endCenter:endRadius:options:)`](drawradialgradient(__startcenter_startradius_endcenter_endradius_options_)~23c853.md) — Paints a gradient fill that varies along the area defined by the provided starting and ending circles.
- [`drawLinearGradient(_:start:end:options:)`](drawlineargradient(__start_end_options_)~f88ccc.md) — Paints a gradient fill that varies along the line defined by the provided starting and ending points.

### Drawing Gradients and Shadings

- [`drawLinearGradient(_:start:end:options:)`](drawlineargradient(__start_end_options_)~f88ccc.md) — Paints a gradient fill that varies along the line defined by the provided starting and ending points.
- [`drawRadialGradient(_:startCenter:startRadius:endCenter:endRadius:options:)`](drawradialgradient(__startcenter_startradius_endcenter_endradius_options_)~23c853.md) — Paints a gradient fill that varies along the area defined by the provided starting and ending circles.
- [`CGGradientDrawingOptions`](../cggradientdrawingoptions.md) — Drawing locations for gradients.
