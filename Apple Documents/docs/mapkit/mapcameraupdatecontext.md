---
title: "MapCameraUpdateContext"
path: /documentation/mapkit/mapcameraupdatecontext
url: https://developer.apple.com/documentation/mapkit/mapcameraupdatecontext
kind: struct
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# MapCameraUpdateContext

*Structure*

A structure that defines additional information about the map camera.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct MapCameraUpdateContext
```

## Topics

### Accessing information about the camera

- [`camera`](mapcameraupdatecontext/camera.md) — The current map camera.
- [`rect`](mapcameraupdatecontext/rect.md) — A map rectangle that approximates the view of the map’s camera.
- [`region`](mapcameraupdatecontext/region.md) — A map region that approximates the view of the map’s camera.

## See Also

### Map customization

- [`MapCamera`](mapcamera.md) — Defines a virtual viewpoint above the map surface.
- [`MapCameraBounds`](mapcamerabounds.md) — Defines an optional boundary of an area within which the map’s center needs to remain.
- [`MapCameraPosition`](mapcameraposition.md) — A structure that describes how to position the map’s camera within the map.
- [`MapCameraUpdateFrequency`](mapcameraupdatefrequency.md) — A structure that describes when the map camera updates.
