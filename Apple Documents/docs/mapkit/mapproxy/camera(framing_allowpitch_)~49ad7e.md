---
title: "camera(framing:allowPitch:)"
path: /documentation/mapkit/mapproxy/camera(framing:allowpitch:)
url: https://developer.apple.com/documentation/mapkit/mapproxy/camera(framing:allowpitch:)
kind: method
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# camera(framing:allowPitch:)

*Instance Method*

Creates a camera in the context of the map that frames the given map item.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
func camera(framing item: MKMapItem, allowPitch: Bool = true) -> MapCamera
```

## Parameters

- `item`: The [`MKMapItem`](../mkmapitem.md) to frame.
- `allowPitch`: A Boolean value that indicates whether you can pitch the camera to frame the content.

## Return Value

Returns a [`MapCamera`](../mapcamera.md) with the framing region and pitch you specified.

## See Also

### Creating a camera proxy

- [`camera(framing:)`](camera(framing_)-1asl2~30088e.md) — Creates a camera in the context of the map that frames the given coordinate region.
- [`camera(framing:)`](camera(framing_)-uxov~d00e3c.md) — Creates a camera in the context of the map that frames the given map rectangle.
