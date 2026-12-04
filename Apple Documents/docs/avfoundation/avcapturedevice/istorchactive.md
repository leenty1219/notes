---
title: "isTorchActive"
path: /documentation/avfoundation/avcapturedevice/istorchactive
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/istorchactive
kind: property
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# isTorchActive

*Instance Property*

A Boolean value that indicates whether the device’s torch is currently active.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```swift
var isTorchActive: Bool { get }
```

## Discussion

A torch must be present on the device and currently available before it can be active.

This property is key-value observable.

## See Also

### Configuring torch settings

- [`hasTorch`](hastorch.md) — A Boolean value that specifies whether the capture device has a torch.
- [`isTorchAvailable`](istorchavailable.md) — A Boolean value that indicates whether the torch is currently available for use.
- [`torchLevel`](torchlevel.md) — The current torch brightness level.
- [`torchMode`](torchmode-swift.property.md) — The current torch mode.
- [`AVCaptureDevice.TorchMode`](torchmode-swift.enum.md) — Constants to specify the capture device’s torch mode.
- [`isTorchModeSupported(_:)`](istorchmodesupported(__)~4a3984.md) — Returns a Boolean value that indicates whether the device supports the specified torch mode.
- [`setTorchModeOn(level:)`](settorchmodeon(level_)~269c18.md) — Sets the illumination level when in torch mode.
- [`maxAvailableTorchLevel`](maxavailabletorchlevel.md) — A constant that indicates to set the torch to its maximum level.
