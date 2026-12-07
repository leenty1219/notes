---
title: "pointOfInterestFilter"
path: /documentation/mapkit/mkmapview/pointofinterestfilter
url: https://developer.apple.com/documentation/mapkit/mkmapview/pointofinterestfilter
kind: property
module: MapKit
platforms: "iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), tvOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# pointOfInterestFilter

*Instance Property*

The filter to use for determining the points of interest that appear on the map.

**Availability:** iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), tvOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
@NSCopying var pointOfInterestFilter: MKPointOfInterestFilter? { get set }
```

## See Also

### Configuring the map display

- [`setCamera(_:animated:)`](setcamera(__animated_)~6ae767.md) — Changes the camera to use for determining the map’s viewing parameters, and optionally animates the change.
- [`camera`](camera.md) — The camera to use for determining the appearance of the map.
- [`showsCompass`](showscompass.md) — A Boolean value that indicates whether the map displays a compass control.
- [`showsPitchControl`](showspitchcontrol.md) — A Boolean value that indicates whether the map displays the pitch control.
- [`showsScale`](showsscale.md) — A Boolean value that indicates whether the map shows scale information.
- [`showsZoomControls`](showszoomcontrols.md) — A Boolean value that indicates whether the map displays zoom controls.
- [`showsBuildings`](showsbuildings.md) — A Boolean value that indicates whether the map displays extruded building information on supported map types. *(deprecated)*
- [`showsPointsOfInterest`](showspointsofinterest.md) — A Boolean value that indicates whether the map displays point-of-interest information. *(deprecated)*
- [`showsTraffic`](showstraffic.md) — A Boolean value that indicates whether the map displays traffic information. *(deprecated)*
