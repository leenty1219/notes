---
title: "init(device:action:)"
path: /documentation/avfoundation/avcapturesystemexposurebiasslider/init(device:action:)
url: https://developer.apple.com/documentation/avfoundation/avcapturesystemexposurebiasslider/init(device:action:)
kind: init
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# init(device:action:)

*Initializer*

Creates a slider to control the exposure bias of the specified capture device with an action to respond to exposure bias changes.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
init(device: AVCaptureDevice, action: @escaping @MainActor @Sendable (Float) -> Void)
```

## Parameters

- `device`: The capture device to control.
- `action`: An action the system calls on the main actor to handle changes to the device’s [`exposureTargetBias`](../avcapturedevice/exposuretargetbias.md) property.

## Discussion

The system only calls the specified action when the exposure bias slider changes the device’s [`videoZoomFactor`](../avcapturedevice/videozoomfactor.md) property value. If you need to react to other sources of changes to the exposure target bias, use key-value observation instead.

> **Important**
>
>  Don’t change the capture device’s exposure target bias when the system calls the action.

## See Also

### Creating an exposure bias slider

- [`init(device:)`](init(device_)~3cfc92.md) — Creates a slider to control the exposure bias of the specified capture device.
