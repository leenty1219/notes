---
title: "init(stops:center:startRadiusFraction:endRadiusFraction:)"
path: /documentation/swiftui/ellipticalgradient/init(stops:center:startradiusfraction:endradiusfraction:)
url: https://developer.apple.com/documentation/swiftui/ellipticalgradient/init(stops:center:startradiusfraction:endradiusfraction:)
kind: init
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(stops:center:startRadiusFraction:endRadiusFraction:)

*Initializer*

Creates an elliptical gradient from a collection of color stops.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
nonisolated init(stops: [Gradient.Stop], center: UnitPoint = .center, startRadiusFraction: CGFloat = 0, endRadiusFraction: CGFloat = 0.5)
```

## Discussion

For example, an elliptical gradient centered on the top-leading corner of the view, with some extra green area:

```swift
EllipticalGradient(
    stops: [
        .init(color: .blue, location: 0.0),
        .init(color: .green, location: 0.9),
        .init(color: .green, location: 1.0),
    ],
    center: .topLeading,
    startRadiusFraction: 0,
    endRadiusFraction: 1)
```

- stops: The colors and their parametric locations.
- center: The center of the circle, in [0, 1] coordinates.
- startRadiusFraction: The start radius value, as a fraction between zero and one. Zero maps to the center point, one maps to the diameter of the unit circle.
- endRadiusFraction: The end radius value, as a fraction between zero and one. Zero maps to the center point, one maps to the diameter of the unit circle.

## See Also

### Creating an elliptical gradient

- [`init(gradient:center:startRadiusFraction:endRadiusFraction:)`](init(gradient_center_startradiusfraction_endradiusfraction_)~a2b113.md) — Creates an elliptical gradient.
- [`init(colors:center:startRadiusFraction:endRadiusFraction:)`](init(colors_center_startradiusfraction_endradiusfraction_)~cc303c.md) — Creates an elliptical gradient from a collection of colors.
