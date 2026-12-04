---
title: "HKVO2MaxTestType"
path: /documentation/healthkit/hkvo2maxtesttype
url: https://developer.apple.com/documentation/healthkit/hkvo2maxtesttype
kind: enum
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+"
---

# HKVO2MaxTestType

*Enumeration*

Methods for calculating the user’s VO2 max rate.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+

```swift
enum HKVO2MaxTestType
```

## Overview

VO2 max represents the maximal oxygen consumption during incremental exercise. VO2 max is an important indicator of fitness and endurance.

## Topics

### Test Types

- [`HKVO2MaxTestType.maxExercise`](hkvo2maxtesttype/maxexercise.md) — A test that measures VO2 max rate by monitoring exercise to the user’s physical limit.
- [`HKVO2MaxTestType.predictionSubMaxExercise`](hkvo2maxtesttype/predictionsubmaxexercise.md) — A calculation that estimates VO2 max rate based on low-intensity exercise.
- [`HKVO2MaxTestType.predictionNonExercise`](hkvo2maxtesttype/predictionnonexercise.md) — A calculation that estimates VO2 max rate without any exercise.

### Enumeration Cases

- [`HKVO2MaxTestType.predictionStepTest`](hkvo2maxtesttype/predictionsteptest.md)

### Initializers

- [`init(rawValue:)`](hkvo2maxtesttype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
