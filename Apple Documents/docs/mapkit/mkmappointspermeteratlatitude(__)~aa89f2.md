---
title: "MKMapPointsPerMeterAtLatitude(_:)"
path: /documentation/mapkit/mkmappointspermeteratlatitude(_:)
url: https://developer.apple.com/documentation/mapkit/mkmappointspermeteratlatitude(_:)
kind: func
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# MKMapPointsPerMeterAtLatitude(_:)

*Function*

Returns the number of map points that represent one meter at the specified latitude.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
func MKMapPointsPerMeterAtLatitude(_ latitude: CLLocationDegrees) -> Double
```

## Parameters

- `latitude`: The latitude for which to return the value.

## Return Value

The number of map points that span one meter.

## Discussion

The number of map points per meter increases as the latitude approaches the poles.

## See Also

### Getting the distance between points

- [`distance(to:)`](mkmappoint/distance(to_)~55ea9d.md) — Returns the number of meters between two map points.
- [`MKMetersPerMapPointAtLatitude(_:)`](mkmeterspermappointatlatitude(__)~4e4ace.md) — Returns the distance that one map point spans at the specified latitude.
