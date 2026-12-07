---
title: "colorMatrix(_:)"
path: /documentation/swiftui/graphicscontext/filter/colormatrix(_:)
url: https://developer.apple.com/documentation/swiftui/graphicscontext/filter/colormatrix(_:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# colorMatrix(_:)

*Type Method*

Returns a filter that multiplies by a given color matrix.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func colorMatrix(_ matrix: ColorMatrix) -> GraphicsContext.Filter
```

## Parameters

- `matrix`: A [`ColorMatrix`](../../colormatrix.md) instance used by the filter.

## Return Value

A filter that transforms color using the given matrix.

## Discussion

This filter is equivalent to the `feColorMatrix` filter primitive defined by the Scalable Vector Graphics (SVG) specification.

The filter creates the output color `[R', G', B', A']` at each pixel from an input color `[R, G, B, A]` by multiplying the input color by the square matrix formed by the first four columns of the [`ColorMatrix`](../../colormatrix.md), then adding the fifth column to the result:

```swift
R' = r1 ✕ R + r2 ✕ G + r3 ✕ B + r4 ✕ A + r5
G' = g1 ✕ R + g2 ✕ G + g3 ✕ B + g4 ✕ A + g5
B' = b1 ✕ R + b2 ✕ G + b3 ✕ B + b4 ✕ A + b5
A' = a1 ✕ R + a2 ✕ G + a3 ✕ B + a4 ✕ A + a5
```

## See Also

### Manipulating color

- [`saturation(_:)`](saturation(__)~c8777d.md) — Returns a filter that applies a saturation adjustment.
- [`colorInvert(_:)`](colorinvert(__)~75ccd4.md) — Returns a filter that inverts the color of their results.
- [`colorMultiply(_:)`](colormultiply(__)~7ec0e8.md) — Returns a filter that multiplies each color component by the matching component of a given color.
- [`hueRotation(_:)`](huerotation(__)~60caa0.md) — Returns a filter that applies a hue rotation adjustment.
- [`grayscale(_:)`](grayscale(__)~90f8b3.md) — Returns a filter that applies a grayscale adjustment.
