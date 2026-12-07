---
title: "defaultHigh"
path: /documentation/mapkit/mkfeaturedisplaypriority/defaulthigh
url: https://developer.apple.com/documentation/mapkit/mkfeaturedisplaypriority/defaulthigh
kind: property
module: MapKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# defaultHigh

*Type Property*

A constant indicating that the item’s display priority is high.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
static var defaultHigh: MKFeatureDisplayPriority { get }
```

## Discussion

An annotation view with this priority is removed from the map when its bounds collide with the bounds of another view with a higher priority. If the priorities of the two views are equal, the view furthest from the center of the map’s visible region is hidden first.

## See Also

### Priorities

- [`required`](required.md) — A constant indicating that the item is required.
- [`defaultLow`](defaultlow.md) — A constant indicating that the item’s display priority is low.
