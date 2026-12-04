---
title: "torchLevel"
path: /documentation/avfoundation/avcapturedevice/torchlevel
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/torchlevel
kind: property
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# torchLevel

*Instance Property*

The current torch brightness level.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```swift
var torchLevel: Float { get }
```

## Discussion

The value of this property is a floating-point number whose value is in the range 0.0 to 1.0. A torch level of 0.0 indicates that the torch is off. A torch level of 1.0 represents the theoretical maximum value, although the actual maximum value may be lower if the device is currently overheated.

This property is key-value observable.

## See Also

### Configuring torch settings

- [`hasTorch`](hastorch.md) — A Boolean value that specifies whether the capture device has a torch.
- [`isTorchAvailable`](istorchavailable.md) — A Boolean value that indicates whether the torch is currently available for use.
- [`isTorchActive`](istorchactive.md) — A Boolean value that indicates whether the device’s torch is currently active.
- [`torchMode`](torchmode-swift.property.md) — The current torch mode.
- [`AVCaptureDevice.TorchMode`](torchmode-swift.enum.md) — Constants to specify the capture device’s torch mode.
- [`isTorchModeSupported(_:)`](istorchmodesupported(__)~4a3984.md) — Returns a Boolean value that indicates whether the device supports the specified torch mode.
- [`setTorchModeOn(level:)`](settorchmodeon(level_)~269c18.md) — Sets the illumination level when in torch mode.
- [`maxAvailableTorchLevel`](maxavailabletorchlevel.md) — A constant that indicates to set the torch to its maximum level.
