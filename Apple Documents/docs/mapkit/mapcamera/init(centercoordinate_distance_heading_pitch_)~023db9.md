---
title: "init(centerCoordinate:distance:heading:pitch:)"
path: /documentation/mapkit/mapcamera/init(centercoordinate:distance:heading:pitch:)
url: https://developer.apple.com/documentation/mapkit/mapcamera/init(centercoordinate:distance:heading:pitch:)
kind: init
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# init(centerCoordinate:distance:heading:pitch:)

*Initializer*

Creates a camera using the specified distance, pitch, and heading information.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
init(centerCoordinate: CLLocationCoordinate2D, distance: Double, heading: Double = 0, pitch: Double = 0)
```

## Parameters

- `centerCoordinate`: The map coordinate at the center of the map view.
- `distance`: The distance from the center point of the map to the camera, in meters.
- `heading`: The heading of the camera, in degrees, relative to true North.
- `pitch`: The viewing angle of the camera, in degrees.

## See Also

### Creating a map camera

- [`init(_:)`](init(__)~00a2b9.md) — Creates a map camera from the given MapKit camera object.
