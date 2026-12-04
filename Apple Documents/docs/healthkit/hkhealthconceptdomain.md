---
title: "HKHealthConceptDomain"
path: /documentation/healthkit/hkhealthconceptdomain
url: https://developer.apple.com/documentation/healthkit/hkhealthconceptdomain
kind: struct
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# HKHealthConceptDomain

*Structure*

A domain that represents a health concept.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct HKHealthConceptDomain
```

## Overview

A health concept describes what type of medical information a concept belongs to. For example, the medication domain groups all medication concepts together.

## Topics

### Initializers

- [`init(rawValue:)`](hkhealthconceptdomain/init(rawvalue_)~856649.md)

### Type Properties

- [`medication`](hkhealthconceptdomain/medication.md) — The domain that represents medication concepts.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Medication queries

- [`HKClinicalCoding`](hkclinicalcoding.md) — A clinical coding that represents a medical concept using a standardized coding system.
- [`HKHealthConceptIdentifier`](hkhealthconceptidentifier.md) — A unique identifier for a specific health concept within a domain.
- [`HKMedicationConcept`](hkmedicationconcept.md) — An object that describes a specific medication concept.
- [`HKMedicationDoseEvent`](hkmedicationdoseevent.md)
- [`HKMedicationDoseEventType`](hkmedicationdoseeventtype.md)
- [`HKUserAnnotatedMedication`](hkuserannotatedmedication.md) — A reference to the tracked medication and the details a person can customize.
- [`HKUserAnnotatedMedicationQuery`](hkuserannotatedmedicationquery.md)
- [`HKUserAnnotatedMedicationType`](hkuserannotatedmedicationtype.md)
- [`HKMedicationGeneralForm`](hkmedicationgeneralform.md) — The manufactured form of a medication.
- [`HKUserAnnotatedMedicationQueryDescriptor`](hkuserannotatedmedicationquerydescriptor.md)
