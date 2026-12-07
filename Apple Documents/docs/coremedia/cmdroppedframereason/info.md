---
title: "CMDroppedFrameReason.Info"
path: /documentation/coremedia/cmdroppedframereason/info
url: https://developer.apple.com/documentation/coremedia/cmdroppedframereason/info
kind: enum
module: Core Media
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CMDroppedFrameReason.Info

*Enumeration*

Provides additional information regarding the dropped video frame.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
enum Info
```

## Topics

### Enumeration Cases

- [`CMDroppedFrameReason.Info.cameraModeSwitch`](info/cameramodeswitch.md) — A discontinuity was caused by a camera mode switch.

## Relationships

### Conforms To

- [`CVAttachmentValueRepresentable`](../../corevideo/cvattachmentvaluerepresentable.md) — Allows Swift types to be used as buffer attachment value.
- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
