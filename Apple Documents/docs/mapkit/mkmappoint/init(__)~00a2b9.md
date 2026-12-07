---
title: "init(_:)"
path: /documentation/mapkit/mkmappoint/init(_:)
url: https://developer.apple.com/documentation/mapkit/mkmappoint/init(_:)
kind: init
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+"
---

# init(_:)

*Initializer*

Creates the map point data structure that corresponds to the specified coordinate.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 2.0+

```swift
init(_ coordinate: CLLocationCoordinate2D)
```

## Parameters

- `coordinate`: The coordinate containing the latitude and longitude values for the desired point.

## Return Value

The map point value that corresponds to the specified coordinate on a two-dimensional map projection.

## See Also

### Creating a map point

- [`init()`](init().md) — Creates a map point at an unspecified point.
- [`init(x:y:)`](init(x_y_)~0b9e13.md) — Creates a new map point structure from the specified values.
