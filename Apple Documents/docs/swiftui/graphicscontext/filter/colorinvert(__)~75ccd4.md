---
title: "colorInvert(_:)"
path: /documentation/swiftui/graphicscontext/filter/colorinvert(_:)
url: https://developer.apple.com/documentation/swiftui/graphicscontext/filter/colorinvert(_:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# colorInvert(_:)

*Type Method*

Returns a filter that inverts the color of their results.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func colorInvert(_ amount: Double = 1) -> GraphicsContext.Filter
```

## Parameters

- `amount`: The inversion amount. A value of one results in total inversion, while a value of zero leaves the result unchanged. Other values apply a linear multiplier effect.

## Return Value

A filter that applies a color inversion.

## Discussion

This filter is equivalent to the `invert` filter primitive defined by the Scalable Vector Graphics (SVG) specification.

## See Also

### Manipulating color

- [`saturation(_:)`](saturation(__)~c8777d.md) — Returns a filter that applies a saturation adjustment.
- [`colorMultiply(_:)`](colormultiply(__)~7ec0e8.md) — Returns a filter that multiplies each color component by the matching component of a given color.
- [`hueRotation(_:)`](huerotation(__)~60caa0.md) — Returns a filter that applies a hue rotation adjustment.
- [`grayscale(_:)`](grayscale(__)~90f8b3.md) — Returns a filter that applies a grayscale adjustment.
- [`colorMatrix(_:)`](colormatrix(__)~b4a13a.md) — Returns a filter that multiplies by a given color matrix.
