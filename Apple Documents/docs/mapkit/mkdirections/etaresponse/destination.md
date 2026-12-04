---
title: "destination"
path: /documentation/mapkit/mkdirections/etaresponse/destination
url: https://developer.apple.com/documentation/mapkit/mkdirections/etaresponse/destination
kind: property
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# destination

*Instance Property*

The end point of the route.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
var destination: MKMapItem { get }
```

## Discussion

The item in this property may contain additional details that aren’t in the original item you use to create the [`MKDirections.Request`](../request.md) object.

## See Also

### Getting the end points

- [`source`](source.md) — The start point of the route.
