---
title: "medicationRecord"
path: /documentation/healthkit/hkclinicaltypeidentifier/medicationrecord
url: https://developer.apple.com/documentation/healthkit/hkclinicaltypeidentifier/medicationrecord
kind: property
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+"
---

# medicationRecord

*Type Property*

A type identifier for records of medication.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+

```swift
static let medicationRecord: HKClinicalTypeIdentifier
```

## Mentioned in

- [Accessing Health Records](../accessing-health-records.md)

## See Also

### Related Documentation

- [`HKClinicalType`](../hkclinicaltype.md) — A type that identifies samples that contain clinical record data.
- [`medicationOrder`](../hkfhirresourcetype/medicationorder.md) — A type that identifies FHIR resources for prescriptions or other orders for medication.
- [`medicationDispense`](../hkfhirresourcetype/medicationdispense.md) — A type that identifies FHIR resources for the delivery of medication (usually in response to a prescription).
- [`medicationStatement`](../hkfhirresourcetype/medicationstatement.md) — A type that identifies FHIR resources for statements about medication taken by the patient.

### Clinical Record Type Identifiers

- [`allergyRecord`](allergyrecord.md) — A type identifier for records of allergic or intolerant reactions.
- [`clinicalNoteRecord`](clinicalnoterecord.md) — A type identifier for records of clinical notes.
- [`conditionRecord`](conditionrecord.md) — A type identifier for records of a condition, problem, diagnosis, or other event.
- [`immunizationRecord`](immunizationrecord.md) — A type identifier for records of the current or historical administration of vaccines.
- [`labResultRecord`](labresultrecord.md) — A type identifier for records of lab results.
- [`procedureRecord`](procedurerecord.md) — A type identifier for records of procedures.
- [`vitalSignRecord`](vitalsignrecord.md) — A type identifier for records of vital signs.
- [`coverageRecord`](coveragerecord.md) — A type identifier for records containing information about the user’s insurance coverage.
