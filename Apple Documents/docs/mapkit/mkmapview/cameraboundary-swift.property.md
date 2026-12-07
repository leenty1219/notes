---
title: "cameraBoundary"
path: /documentation/mapkit/mkmapview/cameraboundary-swift.property
url: https://developer.apple.com/documentation/mapkit/mkmapview/cameraboundary-swift.property
kind: property
module: MapKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# cameraBoundary

*Instance Property*

The boundary of the area within which the map view’s center needs to remain.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
@NSCopying var cameraBoundary: MKMapView.CameraBoundary? { get set }
```

## See Also

### Constraining the map view

- [`setCameraBoundary(_:animated:)`](setcameraboundary(__animated_)~f30d77.md) — Sets the camera boundary for the map view, specifying whether to use animation.
- [`setCameraZoomRange(_:animated:)`](setcamerazoomrange(__animated_)~1c2e23.md) — Sets the camera zoom range for the map view, specifying whether to use animation.
- [`cameraZoomRange`](camerazoomrange-swift.property.md) — The zoom range to apply to the map view.
- [`MKMapView.CameraBoundary`](cameraboundary-swift.class.md) — A boundary of an area within which the map’s center needs to remain.
- [`MKMapView.CameraZoomRange`](camerazoomrange-swift.class.md) — A camera zoom range that limits the distances to which the user can zoom.
