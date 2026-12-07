---
title: "distance"
path: /documentation/mapkit/mkroute/step/distance
url: https://developer.apple.com/documentation/mapkit/mkroute/step/distance
kind: property
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# distance

*Instance Property*

The step distance, in meters.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
var distance: CLLocationDistance { get }
```

## Discussion

This property reflects the distance that the user covers while traversing the path of the step. It isn’t a lilnear distance between the start and end points of the step.

## See Also

### Getting additional step details

- [`instructions`](instructions.md) — The written instructions for following the path that the step represents.
- [`notice`](notice.md) — Additional notices that apply to the step.
- [`transportType`](transporttype.md) — The transport type of the step.
