---
title: "init(x:y:width:height:)"
path: /documentation/mapkit/mkmaprect/init(x:y:width:height:)
url: https://developer.apple.com/documentation/mapkit/mkmaprect/init(x:y:width:height:)
kind: init
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# init(x:y:width:height:)

*Initializer*

Creates a new map rectangle structure from the specified values.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
init(x: Double, y: Double, width: Double, height: Double)
```

## Parameters

- `x`: The point along the east-west axis of the map projection to use for the origin.
- `y`: The point along the north-south axis of the map projection to use for the origin.
- `width`: The width of the rectangle (measured using map points).
- `height`: The height of the rectangle (measured using map points).

## Return Value

A map rectangle with the specified values.

## See Also

### Creating a map rectangle

- [`init()`](init().md) — Creates the rectangle with an empty region.
- [`init(origin:size:)`](init(origin_size_)~c45e62.md) — Creates the map rectangle with the specified point and size.
- [`init(_:)`](../mkcoordinateregion/init(__)~00a2b9.md) — Returns the region that corresponds to the specified map rectangle.
