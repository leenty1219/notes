---
title: "AVCaptureDevice.Format.AutoFocusSystem"
path: /documentation/avfoundation/avcapturedevice/format/autofocussystem-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/autofocussystem-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# AVCaptureDevice.Format.AutoFocusSystem

*Enumeration*

An enumeration of auto focus systems.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```swift
enum AutoFocusSystem
```

## Topics

### Systems

- [`AVCaptureDevice.Format.AutoFocusSystem.none`](autofocussystem-swift.enum/none.md) — Autofocus isn’t available.
- [`AVCaptureDevice.Format.AutoFocusSystem.contrastDetection`](autofocussystem-swift.enum/contrastdetection.md) — A slower autofocus system based on differences in contrast.
- [`AVCaptureDevice.Format.AutoFocusSystem.phaseDetection`](autofocussystem-swift.enum/phasedetection.md) — A faster autofoscus system based on differences in light phase.

### Initializers

- [`init(rawValue:)`](autofocussystem-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../../swift/bitwisecopyable.md)
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Determining the auto focus system

- [`autoFocusSystem`](autofocussystem-swift.property.md) — The auto focus system the format uses.
