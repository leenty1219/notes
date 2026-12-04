---
title: "required"
path: /documentation/mapkit/mkfeaturedisplaypriority/required
url: https://developer.apple.com/documentation/mapkit/mkfeaturedisplaypriority/required
kind: property
module: MapKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# required

*Type Property*

A constant indicating that the item is required.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
static var required: MKFeatureDisplayPriority { get }
```

## Discussion

An annotation view with this priority does not participate in clustering.

## See Also

### Priorities

- [`defaultHigh`](defaulthigh.md) — A constant indicating that the item’s display priority is high.
- [`defaultLow`](defaultlow.md) — A constant indicating that the item’s display priority is low.
