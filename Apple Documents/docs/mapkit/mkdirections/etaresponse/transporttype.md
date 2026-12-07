---
title: "transportType"
path: /documentation/mapkit/mkdirections/etaresponse/transporttype
url: https://developer.apple.com/documentation/mapkit/mkdirections/etaresponse/transporttype
kind: property
module: MapKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# transportType

*Instance Property*

The type of conveyance to use for determining the travel time.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var transportType: MKDirectionsTransportType { get }
```

## Discussion

You specify the desired transportation type in your [`MKDirections.Request`](../request.md) object. If you specified [`any`](../../mkdirectionstransporttype/any.md), this property contains the transportation type used to generate the estimated information.

## See Also

### Getting the travel information

- [`expectedTravelTime`](expectedtraveltime.md) — The expected travel time, in seconds.
- [`expectedDepartureDate`](expecteddeparturedate.md) — The expected departure time.
- [`expectedArrivalDate`](expectedarrivaldate.md) — The expected arrival time.
- [`distance`](distance.md) — The expected travel distance, in meters.
