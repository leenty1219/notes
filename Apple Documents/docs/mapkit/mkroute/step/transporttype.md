---
title: "transportType"
path: /documentation/mapkit/mkroute/step/transporttype
url: https://developer.apple.com/documentation/mapkit/mkroute/step/transporttype
kind: property
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# transportType

*Instance Property*

The transport type of the step.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
var transportType: MKDirectionsTransportType { get }
```

## Discussion

This property reflects the transport type employed by the step and may differ from the transport type of the overall route.

## See Also

### Getting additional step details

- [`instructions`](instructions.md) — The written instructions for following the path that the step represents.
- [`notice`](notice.md) — Additional notices that apply to the step.
- [`distance`](distance.md) — The step distance, in meters.
