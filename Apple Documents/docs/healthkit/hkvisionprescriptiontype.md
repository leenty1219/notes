---
title: "HKVisionPrescriptionType"
path: /documentation/healthkit/hkvisionprescriptiontype
url: https://developer.apple.com/documentation/healthkit/hkvisionprescriptiontype
kind: enum
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# HKVisionPrescriptionType

*Enumeration*

The type of vision prescription, for example a prescription for glasses or for contacts.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
enum HKVisionPrescriptionType
```

## Topics

### Prescription types

- [`HKVisionPrescriptionType.glasses`](hkvisionprescriptiontype/glasses.md) — A prescription for glasses.
- [`HKVisionPrescriptionType.contacts`](hkvisionprescriptiontype/contacts.md) — A prescription for contacts.

### Initializers

- [`init(rawValue:)`](hkvisionprescriptiontype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the prescription data

- [`prescriptionType`](hkvisionprescription/prescriptiontype.md) — The type of vision prescription.
- [`dateIssued`](hkvisionprescription/dateissued.md) — The date when the doctor issued the prescription.
- [`expirationDate`](hkvisionprescription/expirationdate.md) — The date when the prescription expires.
