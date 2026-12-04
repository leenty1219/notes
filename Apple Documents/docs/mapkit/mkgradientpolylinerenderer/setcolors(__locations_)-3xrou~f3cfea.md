---
title: "setColors(_:locations:)"
path: /documentation/mapkit/mkgradientpolylinerenderer/setcolors(_:locations:)-3xrou
url: https://developer.apple.com/documentation/mapkit/mkgradientpolylinerenderer/setcolors(_:locations:)-3xrou
kind: method
module: MapKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, tvOS 14.0+, visionOS"
---

# setColors(_:locations:)

*Instance Method*

Sets the iOS colors and corresponding unit distance values to create gradients.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, tvOS 14.0+, visionOS

```swift
func setColors(_ colors: [UIColor], locations: [CGFloat])
```

## Parameters

- `colors`: An array of colors making up the transition points of the gradient.
- `locations`: An array of unit distance values that correspond to the provided colors.

## Discussion

The unit distance value of `0` represents the start of the polyline, and `1` represents the end of the polyline. A gradient may have any number of steps along the length of the polyline.

To determine a location along the polyline, use [`location(atPointIndex:)`](../mkmultipoint/location(atpointindex_)~b6e486.md), or retrieve a set of locations using [`locations`](locations-7k6qz.md).

## See Also

### Accessing the gradient colors

- [`setColors(_:locations:)`](setcolors(__locations_)-1tuft~72e310.md) — Sets the macOS colors and corresponding unit distance values to create gradients.
- [`colors`](colors.md) — An array that represents the gradient’s color transition points.
- [`locations`](locations-7k6qz.md) — An array of location indexes that correspond to their respective colors.
