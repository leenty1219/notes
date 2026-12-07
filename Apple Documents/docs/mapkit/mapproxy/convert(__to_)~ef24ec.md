---
title: "convert(_:to:)"
path: /documentation/mapkit/mapproxy/convert(_:to:)
url: https://developer.apple.com/documentation/mapkit/mapproxy/convert(_:to:)
kind: method
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# convert(_:to:)

*Instance Method*

Converts a map coordinate to a point in the specified coordinate space.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
func convert(_ coordinate: CLLocationCoordinate2D, to space: some CoordinateSpaceProtocol) -> CGPoint?
```

## Parameters

- `coordinate`: The map coordinate to find the corresponding point for.
- `space`: The reference coordinate space for the returned point.

## Return Value

Returns a [`CGPoint`](../../corefoundation/cgpoint.md); otherwise `nil`, if `coordinate` isn’t represented by a point in the [`MapReader`](../mapreader.md) associated with a [`Map`](../map.md).

## See Also

### Converting between coordinate spaces

- [`convert(_:from:)`](convert(__from_)~0ae4fe.md) — Converts a point in the specified coordinate space to a map coordinate.
