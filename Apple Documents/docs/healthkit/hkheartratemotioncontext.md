---
title: "HKHeartRateMotionContext"
path: /documentation/healthkit/hkheartratemotioncontext
url: https://developer.apple.com/documentation/healthkit/hkheartratemotioncontext
kind: enum
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+"
---

# HKHeartRateMotionContext

*Enumeration*

Values that indicate the user’s level of activity when the heart rate sample was measured.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+

```swift
enum HKHeartRateMotionContext
```

## Topics

### Motion Contextes

- [`HKHeartRateMotionContext.active`](hkheartratemotioncontext/active.md) — A value indicating that the user was in motion during the heart rate sample.
- [`HKHeartRateMotionContext.notSet`](hkheartratemotioncontext/notset.md) — A value indicating that the user’s activity level could not be determined.
- [`HKHeartRateMotionContext.sedentary`](hkheartratemotioncontext/sedentary.md) — A value indicating that the user has been still for at least 5 minutes prior to the heart rate sample.

### Initializers

- [`init(rawValue:)`](hkheartratemotioncontext/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Related Documentation

- [`heartRate`](hkquantitytypeidentifier/heartrate.md) — A quantity sample type that measures the user’s heart rate.
