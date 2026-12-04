---
title: "hasTorch"
path: /documentation/avfoundation/avcapturedevice/hastorch
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/hastorch
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# hasTorch

*Instance Property*

A Boolean value that specifies whether the capture device has a torch.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
var hasTorch: Bool { get }
```

## Discussion

A torch is a light source, such as an LED flash, that’s available on the device and used for illuminating captured content or providing general illumination. This property reflects whether the current device has such illumination hardware built-in.

Even if the device has a torch, that torch might not be available for use, so check the value of the [`isTorchAvailable`](istorchavailable.md) property before using it.

This property is key-value observable.

## See Also

### Configuring torch settings

- [`isTorchAvailable`](istorchavailable.md) — A Boolean value that indicates whether the torch is currently available for use.
- [`isTorchActive`](istorchactive.md) — A Boolean value that indicates whether the device’s torch is currently active.
- [`torchLevel`](torchlevel.md) — The current torch brightness level.
- [`torchMode`](torchmode-swift.property.md) — The current torch mode.
- [`AVCaptureDevice.TorchMode`](torchmode-swift.enum.md) — Constants to specify the capture device’s torch mode.
- [`isTorchModeSupported(_:)`](istorchmodesupported(__)~4a3984.md) — Returns a Boolean value that indicates whether the device supports the specified torch mode.
- [`setTorchModeOn(level:)`](settorchmodeon(level_)~269c18.md) — Sets the illumination level when in torch mode.
- [`maxAvailableTorchLevel`](maxavailabletorchlevel.md) — A constant that indicates to set the torch to its maximum level.
