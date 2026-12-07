---
title: "CMSampleBuffer.NotificationKey"
path: /documentation/coremedia/cmsamplebuffer/notificationkey
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/notificationkey
kind: struct
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBuffer.NotificationKey

*Structure*

A key for sample buffer notifications.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct NotificationKey
```

## Topics

### Keys

- [`status`](notificationkey/status.md) — A key to retrieve a status value.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`CMSampleBuffer.Error`](error.md) — A structure that defines errors that occur during framework operations.
- [`CMSampleBuffer.Flags`](flags.md) — Flags that customize the behavior of framework operations.
