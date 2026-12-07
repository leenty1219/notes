---
title: "CGGradientDrawingOptions"
path: /documentation/coregraphics/cggradientdrawingoptions
url: https://developer.apple.com/documentation/coregraphics/cggradientdrawingoptions
kind: struct
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGGradientDrawingOptions

*Structure*

Drawing locations for gradients.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CGGradientDrawingOptions
```

## Topics

### Constants

- [`drawsBeforeStartLocation`](cggradientdrawingoptions/drawsbeforestartlocation.md) — The fill should extend beyond the starting location. The color that extends beyond the starting point is the solid color defined by the [`CGGradient`](cggradient.md) object to be at location 0.
- [`drawsAfterEndLocation`](cggradientdrawingoptions/drawsafterendlocation.md) — The fill should extend beyond the ending location. The color that extends beyond the ending point is the solid color defined by the [`CGGradient`](cggradient.md) object to be at location 1.

### Initializers

- [`init(rawValue:)`](cggradientdrawingoptions/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Drawing Gradients and Shadings

- [`drawLinearGradient(_:start:end:options:)`](cgcontext/drawlineargradient(__start_end_options_)~f88ccc.md) — Paints a gradient fill that varies along the line defined by the provided starting and ending points.
- [`drawRadialGradient(_:startCenter:startRadius:endCenter:endRadius:options:)`](cgcontext/drawradialgradient(__startcenter_startradius_endcenter_endradius_options_)~23c853.md) — Paints a gradient fill that varies along the area defined by the provided starting and ending circles.
- [`drawShading(_:)`](cgcontext/drawshading(__)~46ee00.md) — Fills the clipping path of a context with the specified shading.
