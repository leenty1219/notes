---
title: "MKMetersPerMapPointAtLatitude(_:)"
path: /documentation/mapkit/mkmeterspermappointatlatitude(_:)
url: https://developer.apple.com/documentation/mapkit/mkmeterspermappointatlatitude(_:)
kind: func
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# MKMetersPerMapPointAtLatitude(_:)

*Function*

Returns the distance that one map point spans at the specified latitude.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
func MKMetersPerMapPointAtLatitude(_ latitude: CLLocationDegrees) -> CLLocationDistance
```

## Parameters

- `latitude`: The latitude for which to return the value.

## Return Value

The distance (in meters) spanned by a single map point.

## Discussion

The distance between map points decreases as the latitude approaches the poles. This relationship parallels the relationship between longitudinal coordinates at different latitudes.

## See Also

### Getting the distance between points

- [`distance(to:)`](mkmappoint/distance(to_)~55ea9d.md) — Returns the number of meters between two map points.
- [`MKMapPointsPerMeterAtLatitude(_:)`](mkmappointspermeteratlatitude(__)~aa89f2.md) — Returns the number of map points that represent one meter at the specified latitude.
