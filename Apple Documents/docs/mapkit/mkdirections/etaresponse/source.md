---
title: "source"
path: /documentation/mapkit/mkdirections/etaresponse/source
url: https://developer.apple.com/documentation/mapkit/mkdirections/etaresponse/source
kind: property
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# source

*Instance Property*

The start point of the route.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
var source: MKMapItem { get }
```

## Discussion

This item in this property may contain additional details that aren’t in the original item you use to create the [`MKDirections.Request`](../request.md) object.

## See Also

### Related Documentation

- [Location and Maps Programming Guide](https://developer.apple.com/library/archive/documentation/UserExperience/Conceptual/LocationAwarenessPG/Introduction/Introduction.html#//apple_ref/doc/uid/TP40009497)

### Getting the end points

- [`destination`](destination.md) — The end point of the route.
