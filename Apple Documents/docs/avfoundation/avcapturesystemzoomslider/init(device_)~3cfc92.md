---
title: "init(device:)"
path: /documentation/avfoundation/avcapturesystemzoomslider/init(device:)
url: https://developer.apple.com/documentation/avfoundation/avcapturesystemzoomslider/init(device:)
kind: init
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# init(device:)

*Initializer*

Creates a slider to control the video zoom factor of a capture device.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
init(device: AVCaptureDevice)
```

## Parameters

- `device`: The capture device to control.

## Discussion

You can only create a zoom slider with a device that support’s setting its [`videoZoomFactor`](../avcapturedevice/videozoomfactor.md) property value.

## See Also

### Creating a zoom slider

- [`init(device:action:)`](init(device_action_)~426f30.md) — Creates a slider to control the zoom level of the specified capture device with an action to respond to zoom changes.
