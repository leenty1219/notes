---
title: "camera(framing:)"
path: /documentation/mapkit/mapproxy/camera(framing:)-1asl2
url: https://developer.apple.com/documentation/mapkit/mapproxy/camera(framing:)-1asl2
kind: method
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# camera(framing:)

*Instance Method*

Creates a camera in the context of the map that frames the given coordinate region.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
func camera(framing region: MKCoordinateRegion) -> MapCamera
```

## Parameters

- `region`: The coordinate region to frame.

## Return Value

Returns a [`MapCamera`](../mapcamera.md) with the framing region you specified.

## See Also

### Creating a camera proxy

- [`camera(framing:)`](camera(framing_)-uxov~d00e3c.md) — Creates a camera in the context of the map that frames the given map rectangle.
- [`camera(framing:allowPitch:)`](camera(framing_allowpitch_)~49ad7e.md) — Creates a camera in the context of the map that frames the given map item.
