---
title: "OSAllocatedUnfairLock.Ownership"
path: /documentation/os/osallocatedunfairlock/ownership
url: https://developer.apple.com/documentation/os/osallocatedunfairlock/ownership
kind: enum
module: os
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# OSAllocatedUnfairLock.Ownership

*Enumeration*

An enumeration that represents the ownership status of an unfair lock.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
@frozen enum Ownership
```

## Topics

### Specifying ownership

- [`OSAllocatedUnfairLock.Ownership.owner`](ownership/owner.md) — Describes code that owns the lock.
- [`OSAllocatedUnfairLock.Ownership.notOwner`](ownership/notowner.md) — Describes code that doesn’t own the lock.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Determining lock ownership

- [`precondition(_:)`](precondition(__)~1cc5d9.md) — Asserts if the lock object fails to meet specified ownership requirements.
