---
title: "isTorchModeSupported(_:)"
path: /documentation/avfoundation/avcapturedevice/istorchmodesupported(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/istorchmodesupported(_:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# isTorchModeSupported(_:)

*Instance Method*

Returns a Boolean value that indicates whether the device supports the specified torch mode.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
func isTorchModeSupported(_ torchMode: AVCaptureDevice.TorchMode) -> Bool
```

## Parameters

- `torchMode`: The desired torch mode.

## Return Value

[`true`](../../swift/true.md) if the device supports the torch mode; otherwise, [`false`](../../swift/false.md).

## See Also

### Configuring torch settings

- [`hasTorch`](hastorch.md) — A Boolean value that specifies whether the capture device has a torch.
- [`isTorchAvailable`](istorchavailable.md) — A Boolean value that indicates whether the torch is currently available for use.
- [`isTorchActive`](istorchactive.md) — A Boolean value that indicates whether the device’s torch is currently active.
- [`torchLevel`](torchlevel.md) — The current torch brightness level.
- [`torchMode`](torchmode-swift.property.md) — The current torch mode.
- [`AVCaptureDevice.TorchMode`](torchmode-swift.enum.md) — Constants to specify the capture device’s torch mode.
- [`setTorchModeOn(level:)`](settorchmodeon(level_)~269c18.md) — Sets the illumination level when in torch mode.
- [`maxAvailableTorchLevel`](maxavailabletorchlevel.md) — A constant that indicates to set the torch to its maximum level.
