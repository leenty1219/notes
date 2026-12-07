---
title: "deviceType"
path: /documentation/avkit/avcapturedevicedescriptor/devicetype
url: https://developer.apple.com/documentation/avkit/avcapturedevicedescriptor/devicetype
kind: property
module: AVKit
platforms: "iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+"
---

# deviceType

*Instance Property*

The kind of camera, such as a wide-angle or telephoto camera.

**Availability:** iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+

```swift
var deviceType: AVCaptureDevice.DeviceType { get }
```

## Discussion

This value matches the doc://com.apple.documentation/documentation/avfoundation/avcapturedevice/devicetype of the camera it describes.

## See Also

### Inspecting the device’s characteristics

- [`mediaTypes`](mediatypes.md) — The kinds of media the camera captures.
- [`position`](position.md) — The physical position of the camera on the device.
