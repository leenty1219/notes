---
title: "name"
path: /documentation/mapkit/mkroute/name
url: https://developer.apple.com/documentation/mapkit/mkroute/name
kind: property
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# name

*Instance Property*

The assigned name for the route.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
var name: String { get }
```

## Discussion

The framework localizes the string in this property according to the user’s language preferences. You can display this string to the user from your app’s user interface so that the user can distinguish one route from another.

The string itself describes the route using one of the route’s significant features. For example, a route that uses a major highway for a significant portion of the route might use that highway for its name.

## See Also

### Getting additional route details

- [`hasHighways`](hashighways.md) — A Boolean value that indicates whether the route contains highways.
- [`hasTolls`](hastolls.md) — A Boolean value that indicates whether the route has tolls.
- [`advisoryNotices`](advisorynotices.md) — An array of advisory notice strings for the route.
- [`distance`](distance.md) — The route distance, in meters.
- [`expectedTravelTime`](expectedtraveltime.md) — The expected travel time, in seconds.
- [`transportType`](transporttype.md) — The overall route transport type.
