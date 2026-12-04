---
title: "defaultLow"
path: /documentation/mapkit/mkfeaturedisplaypriority/defaultlow
url: https://developer.apple.com/documentation/mapkit/mkfeaturedisplaypriority/defaultlow
kind: property
module: MapKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# defaultLow

*Type Property*

A constant indicating that the item’s display priority is low.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
static var defaultLow: MKFeatureDisplayPriority { get }
```

## Discussion

An annotation view with this priority is removed from the map when its bounds collide with the bounds of another view with a higher priority. If the priorities of the two views are equal, the view furthest from the center of the map’s visible region is hidden first.

## See Also

### Priorities

- [`required`](required.md) — A constant indicating that the item is required.
- [`defaultHigh`](defaulthigh.md) — A constant indicating that the item’s display priority is high.
