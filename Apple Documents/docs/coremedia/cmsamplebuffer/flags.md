---
title: "CMSampleBuffer.Flags"
path: /documentation/coremedia/cmsamplebuffer/flags
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/flags
kind: struct
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBuffer.Flags

*Structure*

Flags that customize the behavior of framework operations.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Flags
```

## Topics

### Flags

- [`audioBufferListAssure16ByteAlignment`](flags/audiobufferlistassure16bytealignment.md) — Ensure memory involved in audio buffer lists is 16-byte aligned.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Constants

- [`CMSampleBuffer.Error`](error.md) — A structure that defines errors that occur during framework operations.
- [`CMSampleBuffer.NotificationKey`](notificationkey.md) — A key for sample buffer notifications.
