---
title: "AVCaptureDevice.SystemUserInterface"
path: /documentation/avfoundation/avcapturedevice/systemuserinterface
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/systemuserinterface
kind: enum
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+"
---

# AVCaptureDevice.SystemUserInterface

*Enumeration*

Constants that describe the capture device configuration user interfaces.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+

```swift
enum SystemUserInterface
```

## Topics

### User interfaces

- [`AVCaptureDevice.SystemUserInterface.videoEffects`](systemuserinterface/videoeffects.md) — The system user interface for changing the state of video effects.
- [`AVCaptureDevice.SystemUserInterface.microphoneModes`](systemuserinterface/microphonemodes.md) — The system user interface for selecting microphone modes.

### Initializers

- [`init(rawValue:)`](systemuserinterface/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Presenting the configuration user interface

- [`showSystemUserInterface(_:)`](showsystemuserinterface(__)~f0da5b.md) — Displays the system’s user interface to configure video effects or microphone modes.
