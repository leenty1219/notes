---
title: "deskViewCamera"
path: /documentation/avfoundation/avcapturedevice/devicetype-swift.struct/deskviewcamera
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/devicetype-swift.struct/deskviewcamera
kind: property
module: AVFoundation
platforms: "macOS 13.0+"
---

# deskViewCamera

*Type Property*

A virtual overhead camera that captures a user’s desk.

**Availability:** macOS 13.0+

```swift
static let deskViewCamera: AVCaptureDevice.DeviceType
```

## Discussion

This device type provides a distortion-corrected cut out from an ultra wide camera that approximates an overhead view of a user’s physical desktop.

You can use this device type with [`AVCaptureMultiCamSession`](../../avcapturemulticamsession.md).
