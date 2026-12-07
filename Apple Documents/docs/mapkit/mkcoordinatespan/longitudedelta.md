---
title: "longitudeDelta"
path: /documentation/mapkit/mkcoordinatespan/longitudedelta
url: https://developer.apple.com/documentation/mapkit/mkcoordinatespan/longitudedelta
kind: property
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# longitudeDelta

*Instance Property*

The amount of east-to-west distance (measured in degrees) to display for the map region.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var longitudeDelta: CLLocationDegrees
```

## Discussion

The number of kilometers spanned by a longitude range varies based on the current latitude. For example, one degree of longitude spans a distance of approximately 111 kilometers (69 miles) at the equator but shrinks to 0 kilometers at the poles.

## See Also

### Getting the span coordinates

- [`latitudeDelta`](latitudedelta.md) — The amount of north-to-south distance (measured in degrees) to display on the map.
