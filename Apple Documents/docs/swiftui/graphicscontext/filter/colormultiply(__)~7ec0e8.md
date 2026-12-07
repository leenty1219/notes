---
title: "colorMultiply(_:)"
path: /documentation/swiftui/graphicscontext/filter/colormultiply(_:)
url: https://developer.apple.com/documentation/swiftui/graphicscontext/filter/colormultiply(_:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# colorMultiply(_:)

*Type Method*

Returns a filter that multiplies each color component by the matching component of a given color.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static func colorMultiply(_ color: Color) -> GraphicsContext.Filter
```

## Parameters

- `color`: The color that the filter uses for the multiplication operation.

## Return Value

A filter that multiplies color components.

## See Also

### Manipulating color

- [`saturation(_:)`](saturation(__)~c8777d.md) — Returns a filter that applies a saturation adjustment.
- [`colorInvert(_:)`](colorinvert(__)~75ccd4.md) — Returns a filter that inverts the color of their results.
- [`hueRotation(_:)`](huerotation(__)~60caa0.md) — Returns a filter that applies a hue rotation adjustment.
- [`grayscale(_:)`](grayscale(__)~90f8b3.md) — Returns a filter that applies a grayscale adjustment.
- [`colorMatrix(_:)`](colormatrix(__)~b4a13a.md) — Returns a filter that multiplies by a given color matrix.
