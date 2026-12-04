---
title: "init(device:)"
path: /documentation/avfoundation/avcapturesystemexposurebiasslider/init(device:)
url: https://developer.apple.com/documentation/avfoundation/avcapturesystemexposurebiasslider/init(device:)
kind: init
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# init(device:)

*Initializer*

Creates a slider to control the exposure bias of the specified capture device.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
init(device: AVCaptureDevice)
```

## Parameters

- `device`: The capture device to control.

## Discussion

You can only create an exposure bias slider with a device that support’s setting its [`exposureTargetBias`](../avcapturedevice/exposuretargetbias.md) property value.

## See Also

### Creating an exposure bias slider

- [`init(device:action:)`](init(device_action_)~426f30.md) — Creates a slider to control the exposure bias of the specified capture device with an action to respond to exposure bias changes.
