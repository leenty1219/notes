---
title: "linkedDevices"
path: /documentation/avfoundation/avcapturedevice/linkeddevices
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/linkeddevices
kind: property
module: AVFoundation
platforms: "macOS 10.7+"
---

# linkedDevices

*Instance Property*

An array of capture devices that are physically linked to a device.

**Availability:** macOS 10.7+

```swift
var linkedDevices: [AVCaptureDevice] { get }
```

## Discussion

For an external iSight camera, the array contains an [`AVCaptureDevice`](../avcapturedevice.md) instance that represents the external iSight microphone.
