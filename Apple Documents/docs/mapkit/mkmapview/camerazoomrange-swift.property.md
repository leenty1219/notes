---
title: "cameraZoomRange"
path: /documentation/mapkit/mkmapview/camerazoomrange-swift.property
url: https://developer.apple.com/documentation/mapkit/mkmapview/camerazoomrange-swift.property
kind: property
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# cameraZoomRange

*Instance Property*

The zoom range to apply to the map view.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
@NSCopying var cameraZoomRange: MKMapView.CameraZoomRange! { get set }
```

## See Also

### Constraining the map view

- [`setCameraBoundary(_:animated:)`](setcameraboundary(__animated_)~f30d77.md) — Sets the camera boundary for the map view, specifying whether to use animation.
- [`cameraBoundary`](cameraboundary-swift.property.md) — The boundary of the area within which the map view’s center needs to remain.
- [`setCameraZoomRange(_:animated:)`](setcamerazoomrange(__animated_)~1c2e23.md) — Sets the camera zoom range for the map view, specifying whether to use animation.
- [`MKMapView.CameraBoundary`](cameraboundary-swift.class.md) — A boundary of an area within which the map’s center needs to remain.
- [`MKMapView.CameraZoomRange`](camerazoomrange-swift.class.md) — A camera zoom range that limits the distances to which the user can zoom.
