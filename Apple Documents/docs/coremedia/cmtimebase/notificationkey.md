---
title: "CMTimebase.NotificationKey"
path: /documentation/coremedia/cmtimebase/notificationkey
url: https://developer.apple.com/documentation/coremedia/cmtimebase/notificationkey
kind: struct
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimebase.NotificationKey

*Structure*

Constants that describe notification keys.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct NotificationKey
```

## Topics

### Notification Keys

- [`eventTime`](notificationkey/eventtime.md) — A notification that posts by a timebase after a discontinuous time jump.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`CMTimebase.Error`](error.md) — Constants that describe timebase errors.
- [`typeID`](typeid.md) — A Core Foundation type identifier that represents a timebase object.
