---
title: "point(for:)"
path: /documentation/mapkit/mkmapsnapshotter/snapshot/point(for:)
url: https://developer.apple.com/documentation/mapkit/mkmapsnapshotter/snapshot/point(for:)
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# point(for:)

*Instance Method*

Converts the specified map coordinate to a point in the coordinate space of the image.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
func point(for coordinate: CLLocationCoordinate2D) -> CGPoint
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS*

```swift
func point(for coordinate: CLLocationCoordinate2D) -> NSPoint
```
*Platforms: macOS*

## Parameters

- `coordinate`: A map coordinate that you want to convert.

## Return Value

The point in the image’s coordinate space that corresponds to the map location.

## Discussion

If you want to display additional views or content on top of the image, you can use this method to find an appropriate point at which to draw those items.
