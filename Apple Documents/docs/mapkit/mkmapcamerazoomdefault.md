---
title: "MKMapCameraZoomDefault"
path: /documentation/mapkit/mkmapcamerazoomdefault
url: https://developer.apple.com/documentation/mapkit/mkmapcamerazoomdefault
kind: var
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# MKMapCameraZoomDefault

*Global Variable*

A constant value used to represent the default value for zooming in or out on a map.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
let MKMapCameraZoomDefault: CLLocationDistance
```

## Discussion

Use [`MKMapCameraZoomDefault`](mkmapcamerazoomdefault.md) for the minimum or maximum zoom range when you create an instance of [`MKMapView.CameraZoomRange`](mkmapview/camerazoomrange-swift.class.md) to allow the user to zoom to any level that MapKit supports.

## See Also

### Creating a camera zoom range

- [`init(minCenterCoordinateDistance:maxCenterCoordinateDistance:)`](mkmapview/camerazoomrange-swift.class/init(mincentercoordinatedistance_maxcentercoordinatedistance_)~b85dea.md) — Create a camera zoom range by specifying a minimum and maximum distance from your map view’s center coordinates, measured in meters.
- [`init(minCenterCoordinateDistance:)`](mkmapview/camerazoomrange-swift.class/init(mincentercoordinatedistance_)~676f7e.md) — Create a camera zoom range by specifying the minimum distance from your map view’s center coordinate, measured in meters.
- [`init(maxCenterCoordinateDistance:)`](mkmapview/camerazoomrange-swift.class/init(maxcentercoordinatedistance_)~f9afe8.md) — Create a camera zoom range by specifying the maximum distance from your map view’s center coordinate, measured in meters.
