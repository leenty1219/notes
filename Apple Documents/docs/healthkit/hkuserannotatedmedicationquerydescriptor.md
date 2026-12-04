---
title: "HKUserAnnotatedMedicationQueryDescriptor"
path: /documentation/healthkit/hkuserannotatedmedicationquerydescriptor
url: https://developer.apple.com/documentation/healthkit/hkuserannotatedmedicationquerydescriptor
kind: struct
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# HKUserAnnotatedMedicationQueryDescriptor

*Structure*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct HKUserAnnotatedMedicationQueryDescriptor
```

## Topics

### Initializers

- [`init(predicate:limit:)`](hkuserannotatedmedicationquerydescriptor/init(predicate_limit_)~7715f3.md)

### Instance Properties

- [`limit`](hkuserannotatedmedicationquerydescriptor/limit.md) — The maximum number of resulting HKUserAnnotatedMedication objects.
- [`predicate`](hkuserannotatedmedicationquerydescriptor/predicate.md) — The predicate that matches the desired HKUserAnnotatedMedication objects.

### Default Implementations

- [HKAsyncQuery Implementations](hkuserannotatedmedicationquerydescriptor/hkasyncquery-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`HKAsyncQuery`](hkasyncquery.md) — A protocol that defines an asynchronous method for running queries.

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
- [`HKHealthConceptDomain`](hkhealthconceptdomain.md) — A domain that represents a health concept.
- [`HKMedicationGeneralForm`](hkmedicationgeneralform.md) — The manufactured form of a medication.
