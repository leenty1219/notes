---
title: "MapCameraBounds"
path: /documentation/mapkit/mapcamerabounds
url: https://developer.apple.com/documentation/mapkit/mapcamerabounds
kind: struct
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# MapCameraBounds

*Structure*

Defines an optional boundary of an area within which the map’s center needs to remain.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct MapCameraBounds
```

## Overview

Using the `MapCameraBounds` initializers you can also define an optional camera zoom range that limits the distances that a person can zoom the map camera to.

## Topics

### Creating a map camera bounds

- [`init(centerCoordinateBounds:minimumDistance:maximumDistance:)`](mapcamerabounds/init(centercoordinatebounds_minimumdistance_maximumdistance_)-97kis~142998.md) — Creates a camera bounds with the specified region boundary and zoom ranges.
- [`init(centerCoordinateBounds:minimumDistance:maximumDistance:)`](mapcamerabounds/init(centercoordinatebounds_minimumdistance_maximumdistance_)-27z4p~81b82b.md) — Creates a camera bounds with the specified map rectangle boundary and zoom ranges.
- [`init(minimumDistance:maximumDistance:)`](mapcamerabounds/init(minimumdistance_maximumdistance_)~003ce4.md) — Creates a camera bounds with the zoom ranges you specify.

## See Also

### Map customization

- [`MapCamera`](mapcamera.md) — Defines a virtual viewpoint above the map surface.
- [`MapCameraPosition`](mapcameraposition.md) — A structure that describes how to position the map’s camera within the map.
- [`MapCameraUpdateContext`](mapcameraupdatecontext.md) — A structure that defines additional information about the map camera.
- [`MapCameraUpdateFrequency`](mapcameraupdatefrequency.md) — A structure that describes when the map camera updates.
