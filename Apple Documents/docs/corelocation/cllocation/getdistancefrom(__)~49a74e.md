---
title: "getDistanceFrom(_:)"
path: /documentation/corelocation/cllocation/getdistancefrom(_:)
url: https://developer.apple.com/documentation/corelocation/cllocation/getdistancefrom(_:)
kind: method
module: Core Location
platforms: "macOS 10.15+ (deprecated 10.15)"
---

# getDistanceFrom(_:)

*Instance Method*

Returns the distance (measured in meters) from the current object’s location to the specified location.

**Availability:** macOS 10.15+ (deprecated 10.15)

```swift
func getDistanceFrom(_ location: CLLocation) -> CLLocationDistance
```

## Parameters

- `location`: The other location.

## Return Value

The distance (in meters) between the two locations.

## Discussion

This method measures the distance between the location in the current object and the value in the `location` parameter. The distance is calculated by tracing a line between the two points that follows the curvature of the Earth, and measuring the length of the resulting arc. The arc is a smooth curve that does not take into account altitude changes between the two locations.

## See Also

### Measuring the distance between coordinates

- [`distance(from:)`](distance(from_)~ccc13e.md) — Returns the distance (measured in meters) from the current object’s location to the specified location.
