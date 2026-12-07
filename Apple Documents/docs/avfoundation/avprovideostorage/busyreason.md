---
title: "AVProVideoStorage.BusyReason"
path: /documentation/avfoundation/avprovideostorage/busyreason
url: https://developer.apple.com/documentation/avfoundation/avprovideostorage/busyreason
kind: struct
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# AVProVideoStorage.BusyReason

*Structure*

A reason that Pro Video Storage may be busy.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
struct BusyReason
```

## Topics

### Initializers

- [`init(rawValue:)`](busyreason/init(rawvalue_)~856649.md)

### Type Properties

- [`adjustingCapacity`](busyreason/adjustingcapacity.md) — Pro Video Storage is being created or resized.
- [`capturing`](busyreason/capturing.md) — A capture to Pro Video Storage is in progress.
- [`replenishing`](busyreason/replenishing.md) — Pro Video Storage capacity is being replenished.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Determining whether storage is busy

- [`busyReasons`](busyreasons.md) — Whether Pro Video Storage is busy and the associated reasons.
