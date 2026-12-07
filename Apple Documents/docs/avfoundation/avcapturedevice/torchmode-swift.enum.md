---
title: "AVCaptureDevice.TorchMode"
path: /documentation/avfoundation/avcapturedevice/torchmode-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/torchmode-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# AVCaptureDevice.TorchMode

*Enumeration*

Constants to specify the capture device’s torch mode.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
enum TorchMode
```

## Topics

### Torch modes

- [`AVCaptureDevice.TorchMode.off`](torchmode-swift.enum/off.md) — The capture device torch is always off.
- [`AVCaptureDevice.TorchMode.on`](torchmode-swift.enum/on.md) — The capture device torch is always on.
- [`AVCaptureDevice.TorchMode.auto`](torchmode-swift.enum/auto.md) — The capture device continuously monitors light levels and uses the torch when necessary.

### Initializers

- [`init(rawValue:)`](torchmode-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring torch settings

- [`hasTorch`](hastorch.md) — A Boolean value that specifies whether the capture device has a torch.
- [`isTorchAvailable`](istorchavailable.md) — A Boolean value that indicates whether the torch is currently available for use.
- [`isTorchActive`](istorchactive.md) — A Boolean value that indicates whether the device’s torch is currently active.
- [`torchLevel`](torchlevel.md) — The current torch brightness level.
- [`torchMode`](torchmode-swift.property.md) — The current torch mode.
- [`isTorchModeSupported(_:)`](istorchmodesupported(__)~4a3984.md) — Returns a Boolean value that indicates whether the device supports the specified torch mode.
- [`setTorchModeOn(level:)`](settorchmodeon(level_)~269c18.md) — Sets the illumination level when in torch mode.
- [`maxAvailableTorchLevel`](maxavailabletorchlevel.md) — A constant that indicates to set the torch to its maximum level.
