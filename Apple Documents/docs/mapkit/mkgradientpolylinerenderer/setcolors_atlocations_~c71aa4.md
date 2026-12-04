---
title: "setColors:atLocations:"
path: /documentation/mapkit/mkgradientpolylinerenderer/setcolors:atlocations:
url: https://developer.apple.com/documentation/mapkit/mkgradientpolylinerenderer/setcolors:atlocations:
kind: method
module: MapKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# setColors:atLocations:

*Instance Method*

Sets the colors and corresponding unit distance values to create gradients.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```occ
- (void) setColors:(NSArray<UIColor *> *) colors atLocations:(NSArray<NSNumber *> *) locations;
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS*

```occ
- (void) setColors:(NSArray<NSColor *> *) colors atLocations:(NSArray<NSNumber *> *) locations;
```
*Platforms: macOS*

## Parameters

- `colors`: An array of colors making up the transition points of the gradient.
- `locations`: An array of unit distance values that correspond to the provided colors.

## Discussion

The unit distance value of `0` represents the start of the polyline, and `1` represents the end of the polyline. A gradient may have any number of steps along the length of the polyline.

To determine a location along the polyline, use [`location(atPointIndex:)`](../mkmultipoint/location(atpointindex_)~b6e486.md), or retrieve a set of locations using [`locationsAtPointIndexes:`](../mkmultipoint/locationsatpointindexes_~4e2eb7.md).

## See Also

### Accessing the gradient colors

- [`colors`](colors.md) — An array that represents the gradient’s color transition points.
- [`locations`](locations-50knt.md) — An array of location indices corresponding to their respective colors.
