---
title: "saturation(_:)"
path: /documentation/swiftui/graphicscontext/filter/saturation(_:)
url: https://developer.apple.com/documentation/swiftui/graphicscontext/filter/saturation(_:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# saturation(_:)

*Type Method*

Returns a filter that applies a saturation adjustment.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func saturation(_ amount: Double) -> GraphicsContext.Filter
```

## Parameters

- `amount`: The amount of the saturation adjustment. A value of zero to completely desaturates each pixel, while a value of one makes no change. You can use values greater than one.

## Return Value

A filter that applies a saturation adjustment.

## Discussion

This filter is equivalent to the `saturate` filter primitive defined by the Scalable Vector Graphics (SVG) specification.

## See Also

### Manipulating color

- [`colorInvert(_:)`](colorinvert(__)~75ccd4.md) — Returns a filter that inverts the color of their results.
- [`colorMultiply(_:)`](colormultiply(__)~7ec0e8.md) — Returns a filter that multiplies each color component by the matching component of a given color.
- [`hueRotation(_:)`](huerotation(__)~60caa0.md) — Returns a filter that applies a hue rotation adjustment.
- [`grayscale(_:)`](grayscale(__)~90f8b3.md) — Returns a filter that applies a grayscale adjustment.
- [`colorMatrix(_:)`](colormatrix(__)~b4a13a.md) — Returns a filter that multiplies by a given color matrix.
