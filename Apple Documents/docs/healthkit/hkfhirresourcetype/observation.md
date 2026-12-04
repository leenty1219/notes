---
title: "observation"
path: /documentation/healthkit/hkfhirresourcetype/observation
url: https://developer.apple.com/documentation/healthkit/hkfhirresourcetype/observation
kind: property
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+"
---

# observation

*Type Property*

A type that identifies FHIR resources for medical observations, including lab results and vital signs.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+

```swift
static let observation: HKFHIRResourceType
```

## Mentioned in

- [Accessing Health Records](../accessing-health-records.md)

## See Also

### Related Documentation

- [`labResultRecord`](../hkclinicaltypeidentifier/labresultrecord.md) — A type identifier for records of lab results.
- [`vitalSignRecord`](../hkclinicaltypeidentifier/vitalsignrecord.md) — A type identifier for records of vital signs.

### Resource Types

- [`allergyIntolerance`](allergyintolerance.md) — A type that identifies FHIR resources for allergies and intolerances.
- [`condition`](condition.md) — A type that identifies FHIR resources for a condition, problem, diagnosis, or other event.
- [`diagnosticReport`](diagnosticreport.md) — A type that identifies FHIR resources for findings and interpretation of diagnostic tests.
- [`documentReference`](documentreference.md) — A type that identifies FHIR resources for document references.
- [`immunization`](immunization.md) — A type that identifies FHIR resources for the administration of vaccines.
- [`medicationOrder`](medicationorder.md) — A type that identifies FHIR resources for prescriptions or other orders for medication.
- [`medicationDispense`](medicationdispense.md) — A type that identifies FHIR resources for the delivery of medication (usually in response to a prescription).
- [`medicationStatement`](medicationstatement.md) — A type that identifies FHIR resources for statements about medication taken by the patient.
- [`medicationRequest`](medicationrequest.md) — A type that identifies FHIR resources for prescriptions or other orders or requests for medication.
- [`procedure`](procedure.md) — A type that identifies FHIR resources for procedures performed on the patient.
- [`coverage`](coverage.md) — A type that identifies FHIR resources containing information about the user’s insurance coverage.
