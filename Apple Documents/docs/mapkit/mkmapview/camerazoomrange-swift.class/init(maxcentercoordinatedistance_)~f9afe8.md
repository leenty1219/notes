---
title: "init(maxCenterCoordinateDistance:)"
path: /documentation/mapkit/mkmapview/camerazoomrange-swift.class/init(maxcentercoordinatedistance:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/camerazoomrange-swift.class/init(maxcentercoordinatedistance:)
kind: init
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# init(maxCenterCoordinateDistance:)

*Initializer*

Create a camera zoom range by specifying the maximum distance from your map view’s center coordinate, measured in meters.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
convenience init?(maxCenterCoordinateDistance maxDistance: CLLocationDistance)
```

## Parameters

- `maxDistance`: The maximum distance the user can zoom out on a map based on its center point, measured in meters.

  To increase how far out the user can zoom, use a larger distance value. To decrease how far out the user can zoom, use a smaller distance value.

## Discussion

The constant, [`MKMapCameraZoomDefault`](../../mkmapcamerazoomdefault.md), specifies the default distance for [`maxCenterCoordinateDistance`](maxcentercoordinatedistance.md).

## See Also

### Creating a camera zoom range

- [`init(minCenterCoordinateDistance:maxCenterCoordinateDistance:)`](init(mincentercoordinatedistance_maxcentercoordinatedistance_)~b85dea.md) — Create a camera zoom range by specifying a minimum and maximum distance from your map view’s center coordinates, measured in meters.
- [`init(minCenterCoordinateDistance:)`](init(mincentercoordinatedistance_)~676f7e.md) — Create a camera zoom range by specifying the minimum distance from your map view’s center coordinate, measured in meters.
- [`MKMapCameraZoomDefault`](../../mkmapcamerazoomdefault.md) — A constant value used to represent the default value for zooming in or out on a map.
