---
title: "camera(framing:)"
path: /documentation/mapkit/mapproxy/camera(framing:)-uxov
url: https://developer.apple.com/documentation/mapkit/mapproxy/camera(framing:)-uxov
kind: method
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# camera(framing:)

*Instance Method*

Creates a camera in the context of the map that frames the given map rectangle.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
func camera(framing rect: MKMapRect) -> MapCamera
```

## Parameters

- `rect`: The map rectangle to frame.

## Return Value

Returns a [`MapCamera`](../mapcamera.md) that frames the rectangle you specified.

## See Also

### Creating a camera proxy

- [`camera(framing:)`](camera(framing_)-1asl2~30088e.md) — Creates a camera in the context of the map that frames the given coordinate region.
- [`camera(framing:allowPitch:)`](camera(framing_allowpitch_)~49ad7e.md) — Creates a camera in the context of the map that frames the given map item.
