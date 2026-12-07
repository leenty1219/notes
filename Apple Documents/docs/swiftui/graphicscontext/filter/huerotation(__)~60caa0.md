---
title: "hueRotation(_:)"
path: /documentation/swiftui/graphicscontext/filter/huerotation(_:)
url: https://developer.apple.com/documentation/swiftui/graphicscontext/filter/huerotation(_:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# hueRotation(_:)

*Type Method*

Returns a filter that applies a hue rotation adjustment.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func hueRotation(_ angle: Angle) -> GraphicsContext.Filter
```

## Parameters

- `angle`: The amount by which to rotate the hue value of each pixel.

## Return Value

A filter that applies a hue rotation adjustment.

## Discussion

This filter is equivalent to the `hue-rotate` filter primitive defined by the Scalable Vector Graphics (SVG) specification.

## See Also

### Manipulating color

- [`saturation(_:)`](saturation(__)~c8777d.md) — Returns a filter that applies a saturation adjustment.
- [`colorInvert(_:)`](colorinvert(__)~75ccd4.md) — Returns a filter that inverts the color of their results.
- [`colorMultiply(_:)`](colormultiply(__)~7ec0e8.md) — Returns a filter that multiplies each color component by the matching component of a given color.
- [`grayscale(_:)`](grayscale(__)~90f8b3.md) — Returns a filter that applies a grayscale adjustment.
- [`colorMatrix(_:)`](colormatrix(__)~b4a13a.md) — Returns a filter that multiplies by a given color matrix.
