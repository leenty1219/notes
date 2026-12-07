---
title: "expectedTravelTime"
path: /documentation/mapkit/mkroute/expectedtraveltime
url: https://developer.apple.com/documentation/mapkit/mkroute/expectedtraveltime
kind: property
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# expectedTravelTime

*Instance Property*

The expected travel time, in seconds.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
var expectedTravelTime: TimeInterval { get }
```

## Discussion

This expected travel time reflects the time it takes to traverse the route under ideal conditions. The actual amount of time may vary based on conditions.

## See Also

### Getting additional route details

- [`name`](name.md) — The assigned name for the route.
- [`hasHighways`](hashighways.md) — A Boolean value that indicates whether the route contains highways.
- [`hasTolls`](hastolls.md) — A Boolean value that indicates whether the route has tolls.
- [`advisoryNotices`](advisorynotices.md) — An array of advisory notice strings for the route.
- [`distance`](distance.md) — The route distance, in meters.
- [`transportType`](transporttype.md) — The overall route transport type.
