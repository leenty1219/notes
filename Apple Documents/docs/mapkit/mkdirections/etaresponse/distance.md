---
title: "distance"
path: /documentation/mapkit/mkdirections/etaresponse/distance
url: https://developer.apple.com/documentation/mapkit/mkdirections/etaresponse/distance
kind: property
module: MapKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# distance

*Instance Property*

The expected travel distance, in meters.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var distance: CLLocationDistance { get }
```

## Discussion

This property contains the overall distance traversed by the route.

## See Also

### Getting the travel information

- [`expectedTravelTime`](expectedtraveltime.md) — The expected travel time, in seconds.
- [`expectedDepartureDate`](expecteddeparturedate.md) — The expected departure time.
- [`expectedArrivalDate`](expectedarrivaldate.md) — The expected arrival time.
- [`transportType`](transporttype.md) — The type of conveyance to use for determining the travel time.
