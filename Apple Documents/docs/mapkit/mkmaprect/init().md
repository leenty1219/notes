---
title: "init()"
path: /documentation/mapkit/mkmaprect/init()
url: https://developer.apple.com/documentation/mapkit/mkmaprect/init()
kind: init
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# init()

*Initializer*

Creates the rectangle with an empty region.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
init()
```

## Discussion

This method sets the origin point to `(0, 0)` and the size to `(0, 0)`.

## See Also

### Creating a map rectangle

- [`init(origin:size:)`](init(origin_size_)~c45e62.md) — Creates the map rectangle with the specified point and size.
- [`init(x:y:width:height:)`](init(x_y_width_height_)~71188c.md) — Creates a new map rectangle structure from the specified values.
- [`init(_:)`](../mkcoordinateregion/init(__)~00a2b9.md) — Returns the region that corresponds to the specified map rectangle.
