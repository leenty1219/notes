---
title: "transportType"
path: /documentation/mapkit/mkroute/transporttype
url: https://developer.apple.com/documentation/mapkit/mkroute/transporttype
kind: property
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# transportType

*Instance Property*

The overall route transport type.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
var transportType: MKDirectionsTransportType { get }
```

## Discussion

This property reflects the primary transport type used for the route. Individual steps of the route might use different transport types.

## See Also

### Getting additional route details

- [`name`](name.md) — The assigned name for the route.
- [`hasHighways`](hashighways.md) — A Boolean value that indicates whether the route contains highways.
- [`hasTolls`](hastolls.md) — A Boolean value that indicates whether the route has tolls.
- [`advisoryNotices`](advisorynotices.md) — An array of advisory notice strings for the route.
- [`distance`](distance.md) — The route distance, in meters.
- [`expectedTravelTime`](expectedtraveltime.md) — The expected travel time, in seconds.
