---
title: "init(center:radius:)"
path: /documentation/mapkit/mapcircle/init(center:radius:)
url: https://developer.apple.com/documentation/mapkit/mapcircle/init(center:radius:)
kind: init
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# init(center:radius:)

*Initializer*

Creates a circle with the center coordinate and radius you specify.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
init(center coordinate: CLLocationCoordinate2D, radius: CLLocationDistance)
```

## Parameters

- `coordinate`: The location of the center of the circle.
- `radius`: The radius of the circle, in meters.

## See Also

### Creating a map circle

- [`init(_:)`](init(__)~00a2b9.md) — Creates a circle overlay from an existing map circle object.
- [`init(mapRect:)`](init(maprect_)~1e73b4.md) — Creates the largest possible circle centered within the given map rectangle.
