---
title: "CMStillImageLensStabilization"
path: /documentation/coremedia/cmstillimagelensstabilization
url: https://developer.apple.com/documentation/coremedia/cmstillimagelensstabilization
kind: enum
module: Core Media
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CMStillImageLensStabilization

*Enumeration*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
enum CMStillImageLensStabilization
```

## Topics

### Enumeration Cases

- [`CMStillImageLensStabilization.active`](cmstillimagelensstabilization/active.md) — The lens stabilization module was active for the duration this buffer.
- [`CMStillImageLensStabilization.off`](cmstillimagelensstabilization/off.md) — The lens stabilization module was not used during this capture.
- [`CMStillImageLensStabilization.outOfRange`](cmstillimagelensstabilization/outofrange.md) — The motion of the device or duration of the capture was outside of what the stabilization mechanism could support.
- [`CMStillImageLensStabilization.unavailable`](cmstillimagelensstabilization/unavailable.md) — The lens stabilization module was unavailable for use.

## Relationships

### Conforms To

- [`CVAttachmentValueRepresentable`](../corevideo/cvattachmentvaluerepresentable.md) — Allows Swift types to be used as buffer attachment value.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
