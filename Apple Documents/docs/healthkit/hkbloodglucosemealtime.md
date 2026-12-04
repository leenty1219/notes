---
title: "HKBloodGlucoseMealTime"
path: /documentation/healthkit/hkbloodglucosemealtime
url: https://developer.apple.com/documentation/healthkit/hkbloodglucosemealtime
kind: enum
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+"
---

# HKBloodGlucoseMealTime

*Enumeration*

Constants indicating the timing of a blood glucose sample relative to a meal.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+

```swift
enum HKBloodGlucoseMealTime
```

## Topics

### Relative Meal Times

- [`HKBloodGlucoseMealTime.postprandial`](hkbloodglucosemealtime/postprandial.md) — A blood glucose sample taken just after eating a meal.
- [`HKBloodGlucoseMealTime.preprandial`](hkbloodglucosemealtime/preprandial.md) — A blood glucose sample taken just before eating a meal.

### Initializers

- [`init(rawValue:)`](hkbloodglucosemealtime/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
