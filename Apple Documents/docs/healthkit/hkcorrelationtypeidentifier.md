---
title: "HKCorrelationTypeIdentifier"
path: /documentation/healthkit/hkcorrelationtypeidentifier
url: https://developer.apple.com/documentation/healthkit/hkcorrelationtypeidentifier
kind: struct
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# HKCorrelationTypeIdentifier

*Structure*

The identifiers that create correlation type objects.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
struct HKCorrelationTypeIdentifier
```

## Overview

To create an [`HKCorrelationType`](hkcorrelationtype.md) instance, pass an [`HKCorrelationTypeIdentifier`](hkcorrelationtypeidentifier.md) value to the [`correlationType(forIdentifier:)`](hkobjecttype/correlationtype(foridentifier_)~725837.md) method.

## Topics

### Correlation Types

- [`bloodPressure`](hkcorrelationtypeidentifier/bloodpressure.md) — A correlation sample that combines a systolic sample and a diastolic sample into a single blood pressure reading.
- [`food`](hkcorrelationtypeidentifier/food.md) — Food correlation types combine any number of nutritional samples into a single food object.

### Initializers

- [`init(rawValue:)`](hkcorrelationtypeidentifier/init(rawvalue_)~856649.md) — Returns a newly initialized correlation type identifier using the provided string.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating correlation types

- [`correlationType(forIdentifier:)`](hkobjecttype/correlationtype(foridentifier_)~725837.md) — Returns the shared correlation type for the provided identifier.
