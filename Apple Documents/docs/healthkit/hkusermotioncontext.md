---
title: "HKUserMotionContext"
path: /documentation/healthkit/hkusermotioncontext
url: https://developer.apple.com/documentation/healthkit/hkusermotioncontext
kind: enum
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# HKUserMotionContext

*Enumeration*

The type of motion performed during the sample.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
enum HKUserMotionContext
```

## Topics

### Motion contexts

- [`HKUserMotionContext.notSet`](hkusermotioncontext/notset.md) — The person’s motion was not specified.
- [`HKUserMotionContext.active`](hkusermotioncontext/active.md) — The person was active during the sample.
- [`HKUserMotionContext.stationary`](hkusermotioncontext/stationary.md) — The person was stationary during the sample.

### Initializers

- [`init(rawValue:)`](hkusermotioncontext/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
