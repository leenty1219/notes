---
title: "distance(to:)"
path: /documentation/mapkit/mkmappoint/distance(to:)
url: https://developer.apple.com/documentation/mapkit/mkmappoint/distance(to:)
kind: method
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# distance(to:)

*Instance Method*

Returns the number of meters between two map points.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
func distance(to b: MKMapPoint) -> CLLocationDistance
```

## Parameters

- `b`: The second map point.

## Return Value

The number of meters between the specified map points.

## Discussion

This distance reflects the actual distance between the two points on the surface of the globe, taking into account the curvature of the Earth.

## See Also

### Getting the distance between points

- [`MKMetersPerMapPointAtLatitude(_:)`](../mkmeterspermappointatlatitude(__)~4e4ace.md) — Returns the distance that one map point spans at the specified latitude.
- [`MKMapPointsPerMeterAtLatitude(_:)`](../mkmappointspermeteratlatitude(__)~aa89f2.md) — Returns the number of map points that represent one meter at the specified latitude.
