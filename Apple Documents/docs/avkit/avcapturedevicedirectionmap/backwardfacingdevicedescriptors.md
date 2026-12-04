---
title: "backwardFacingDeviceDescriptors"
path: /documentation/avkit/avcapturedevicedirectionmap/backwardfacingdevicedescriptors
url: https://developer.apple.com/documentation/avkit/avcapturedevicedirectionmap/backwardfacingdevicedescriptors
kind: property
module: AVKit
platforms: "iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+"
---

# backwardFacingDeviceDescriptors

*Instance Property*

Descriptions of the capture devices that face away from the view.

**Availability:** iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+

```swift
var backwardFacingDeviceDescriptors: [AVCaptureDeviceDescriptor] { get }
```

## Mentioned in

- [Choosing a camera by the direction it faces](../choosing-a-camera-by-the-direction-it-faces.md)

## Discussion

These devices capture the scene behind the view. Each [`AVCaptureDeviceDescriptor`](../avcapturedevicedescriptor.md) in the array identifies one capture device, which may be a virtual device such as a dual camera. Match its [`uniqueID`](../avcapturedevicedescriptor/uniqueid.md) to obtain the corresponding [`AVCaptureDevice`](../../avfoundation/avcapturedevice.md). The array is empty when no capture device is available or applicable for the current configuration.

## See Also

### Reading the camera directions

- [`forwardFacingDeviceDescriptors`](forwardfacingdevicedescriptors.md) — Descriptions of the capture devices that face the same direction as the view.
