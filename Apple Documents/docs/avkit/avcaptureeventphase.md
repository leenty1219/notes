---
title: "AVCaptureEventPhase"
path: /documentation/avkit/avcaptureeventphase
url: https://developer.apple.com/documentation/avkit/avcaptureeventphase
kind: enum
module: AVKit
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+"
---

# AVCaptureEventPhase

*Enumeration*

Constants that indicate the phase of a system capture event.

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+

```swift
enum AVCaptureEventPhase
```

## Topics

### Creating a phase

- [`init(rawValue:)`](avcaptureeventphase/init(rawvalue_)~856649.md)

### Event phases

- [`AVCaptureEventPhase.began`](avcaptureeventphase/began.md) — A phase that indicates the beginning of a capture event.
- [`AVCaptureEventPhase.ended`](avcaptureeventphase/ended.md) — A phase that indicates the end of a capture event.
- [`AVCaptureEventPhase.cancelled`](avcaptureeventphase/cancelled.md) — A phase that indicates the cancellation of a capture event.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting the event

- [`phase`](avcaptureevent/phase.md) — The current phase of a capture event.
