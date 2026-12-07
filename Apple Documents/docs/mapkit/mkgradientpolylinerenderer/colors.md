---
title: "colors"
path: /documentation/mapkit/mkgradientpolylinerenderer/colors
url: https://developer.apple.com/documentation/mapkit/mkgradientpolylinerenderer/colors
kind: property
module: MapKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# colors

*Instance Property*

An array that represents the gradient’s color transition points.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
var colors: [UIColor] { get }
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS*

```swift
var colors: [NSColor] { get }
```
*Platforms: macOS*

## See Also

### Accessing the gradient colors

- [`setColors(_:locations:)`](setcolors(__locations_)-3xrou~f3cfea.md) — Sets the iOS colors and corresponding unit distance values to create gradients.
- [`setColors(_:locations:)`](setcolors(__locations_)-1tuft~72e310.md) — Sets the macOS colors and corresponding unit distance values to create gradients.
- [`locations`](locations-7k6qz.md) — An array of location indexes that correspond to their respective colors.
