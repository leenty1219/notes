---
title: "medicationRequest"
path: /documentation/healthkit/hkfhirresourcetype/medicationrequest
url: https://developer.apple.com/documentation/healthkit/hkfhirresourcetype/medicationrequest
kind: property
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+"
---

# medicationRequest

*Type Property*

A type that identifies FHIR resources for prescriptions or other orders or requests for medication.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+

```swift
static let medicationRequest: HKFHIRResourceType
```

## Mentioned in

- [Accessing Health Records](../accessing-health-records.md)

## Discussion

FHIR renamed the resource type for medication requests and orders. FHIR DSTU2 uses the [`medicationOrder`](medicationorder.md) resource type, while FHIR R4 uses the [`medicationRequest`](medicationrequest.md) resource type.

## See Also

### Resource Types

- [`allergyIntolerance`](allergyintolerance.md) — A type that identifies FHIR resources for allergies and intolerances.
- [`condition`](condition.md) — A type that identifies FHIR resources for a condition, problem, diagnosis, or other event.
- [`diagnosticReport`](diagnosticreport.md) — A type that identifies FHIR resources for findings and interpretation of diagnostic tests.
- [`documentReference`](documentreference.md) — A type that identifies FHIR resources for document references.
- [`immunization`](immunization.md) — A type that identifies FHIR resources for the administration of vaccines.
- [`medicationOrder`](medicationorder.md) — A type that identifies FHIR resources for prescriptions or other orders for medication.
- [`medicationDispense`](medicationdispense.md) — A type that identifies FHIR resources for the delivery of medication (usually in response to a prescription).
- [`medicationStatement`](medicationstatement.md) — A type that identifies FHIR resources for statements about medication taken by the patient.
- [`observation`](observation.md) — A type that identifies FHIR resources for medical observations, including lab results and vital signs.
- [`procedure`](procedure.md) — A type that identifies FHIR resources for procedures performed on the patient.
- [`coverage`](coverage.md) — A type that identifies FHIR resources containing information about the user’s insurance coverage.
