---
title: "HKHeartRateRecoveryTestType"
path: /documentation/healthkit/hkheartraterecoverytesttype
url: https://developer.apple.com/documentation/healthkit/hkheartraterecoverytesttype
kind: enum
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# HKHeartRateRecoveryTestType

*Enumeration*

The test that measured a person’s heart-rate recovery.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
enum HKHeartRateRecoveryTestType
```

## Topics

### Heart-rate recovery tests

- [`HKHeartRateRecoveryTestType.maxExercise`](hkheartraterecoverytesttype/maxexercise.md) — Measures a person’s actual heart-rate recovery.
- [`HKHeartRateRecoveryTestType.predictionNonExercise`](hkheartraterecoverytesttype/predictionnonexercise.md) — A test that estimates a person’s heart-rate recovery without using exercise.
- [`HKHeartRateRecoveryTestType.predictionSubMaxExercise`](hkheartraterecoverytesttype/predictionsubmaxexercise.md) — A test that estimates a person’s heart-rate recovery using lower-intensity exercise.

### Enumeration Cases

- [`HKHeartRateRecoveryTestType.stepTest`](hkheartraterecoverytesttype/steptest.md)

### Initializers

- [`init(rawValue:)`](hkheartraterecoverytesttype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
