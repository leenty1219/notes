---
title: "region"
path: /documentation/mapkit/mkmapview/cameraboundary-swift.class/region
url: https://developer.apple.com/documentation/mapkit/mkmapview/cameraboundary-swift.class/region
kind: property
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# region

*Instance Property*

The coordinate region that describes the camera boundary.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
var region: MKCoordinateRegion { get }
```

## Discussion

Both the [`mapRect`](maprect.md) and the [`region`](region.md) represent the same camera boundary.

## See Also

### Accessing the boundary

- [`mapRect`](maprect.md) — The map rectangle that describes the camera boundary.
