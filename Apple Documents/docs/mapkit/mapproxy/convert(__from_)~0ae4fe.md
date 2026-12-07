---
title: "convert(_:from:)"
path: /documentation/mapkit/mapproxy/convert(_:from:)
url: https://developer.apple.com/documentation/mapkit/mapproxy/convert(_:from:)
kind: method
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# convert(_:from:)

*Instance Method*

Converts a point in the specified coordinate space to a map coordinate.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
func convert(_ point: CGPoint, from space: some CoordinateSpaceProtocol) -> CLLocationCoordinate2D?
```

## Parameters

- `point`: The point to convert.
- `space`: The reference coordinate space for `point`.

## Return Value

Returns a [`CLLocationCoordinate2D`](../../corelocation/cllocationcoordinate2d.md); or `nil,` if the specified `point` isn’t represented by a point in the [`MapReader`](../mapreader.md) associated with a [`Map`](../map.md).

## See Also

### Converting between coordinate spaces

- [`convert(_:to:)`](convert(__to_)~ef24ec.md) — Converts a map coordinate to a point in the specified coordinate space.
