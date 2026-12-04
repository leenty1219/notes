---
title: "HKAppleWalkingSteadinessClassification"
path: /documentation/healthkit/hkapplewalkingsteadinessclassification
url: https://developer.apple.com/documentation/healthkit/hkapplewalkingsteadinessclassification
kind: enum
module: HealthKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS 1.0+, watchOS 8.0+"
---

# HKAppleWalkingSteadinessClassification

*Enumeration*

A classification of a score based on the steadiness of the user’s gait.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum HKAppleWalkingSteadinessClassification
```

## Overview

Walking Steadiness classifications measures the ability of the user to move with a steady, even gait. You can use the [`HKAppleWalkingSteadinessClassificationForQuantity`](hkapplewalkingsteadinessclassificationforquantity.md), [`HKAppleWalkingSteadinessMaximumQuantityForClassification`](hkapplewalkingsteadinessmaximumquantityforclassification.md), and [`HKAppleWalkingSteadinessMinimumQuantityForClassification`](hkapplewalkingsteadinessminimumquantityforclassification.md) methods to convert between Walking Steadiness scores and the [`HKAppleWalkingSteadinessClassification.low`](hkapplewalkingsteadinessclassification/low.md), [`HKAppleWalkingSteadinessClassification.veryLow`](hkapplewalkingsteadinessclassification/verylow.md), or [`HKAppleWalkingSteadinessClassification.ok`](hkapplewalkingsteadinessclassification/ok.md) classifications.

## Topics

### Accessing classifications

- [`HKAppleWalkingSteadinessClassification.ok`](hkapplewalkingsteadinessclassification/ok.md) — A classification indicating that the stability of the user’s gait is within the normal range.
- [`HKAppleWalkingSteadinessClassification.low`](hkapplewalkingsteadinessclassification/low.md) — A classification indicating that the stability of the user’s gate is below normal.
- [`HKAppleWalkingSteadinessClassification.veryLow`](hkapplewalkingsteadinessclassification/verylow.md) — A classification indicating that the stability of the user’s gate is considerably below normal.

### Accessing extremes

- [`minimum`](hkapplewalkingsteadinessclassification/minimum.md) — The maximum walking steadiness percentage for the classification.
- [`maximum`](hkapplewalkingsteadinessclassification/maximum.md) — The minimum walking steadiness percentage for the classification.

### Initializers

- [`init(for:)`](hkapplewalkingsteadinessclassification/init(for_)~a03a81.md) — Creates a new classification for the provided percentage.
- [`init(rawValue:)`](hkapplewalkingsteadinessclassification/init(rawvalue_)~856649.md)

### Default Implementations

- [CaseIterable Implementations](hkapplewalkingsteadinessclassification/caseiterable-implementations.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`CaseIterable`](../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
