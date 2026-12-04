---
title: "init(origin:size:)"
path: /documentation/mapkit/mkmaprect/init(origin:size:)
url: https://developer.apple.com/documentation/mapkit/mkmaprect/init(origin:size:)
kind: init
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# init(origin:size:)

*Initializer*

Creates the map rectangle with the specified point and size.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
init(origin: MKMapPoint, size: MKMapSize)
```

## Parameters

- `origin`: The origin of the map rectangle as an [`MKMapPoint`](../mkmappoint.md).
- `size`: The size of the map rectangle as an [`MKMapSize`](../mkmapsize.md).

## See Also

### Creating a map rectangle

- [`init()`](init().md) — Creates the rectangle with an empty region.
- [`init(x:y:width:height:)`](init(x_y_width_height_)~71188c.md) — Creates a new map rectangle structure from the specified values.
- [`init(_:)`](../mkcoordinateregion/init(__)~00a2b9.md) — Returns the region that corresponds to the specified map rectangle.
