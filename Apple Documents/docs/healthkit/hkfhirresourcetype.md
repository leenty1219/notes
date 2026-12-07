---
title: "HKFHIRResourceType"
path: /documentation/healthkit/hkfhirresourcetype
url: https://developer.apple.com/documentation/healthkit/hkfhirresourcetype
kind: struct
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+"
---

# HKFHIRResourceType

*Structure*

The FHIR resource types supported in HealthKit.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+

```swift
struct HKFHIRResourceType
```

## Mentioned in

- [Accessing Health Records](accessing-health-records.md)

## Topics

### Resource Types

- [`allergyIntolerance`](hkfhirresourcetype/allergyintolerance.md) — A type that identifies FHIR resources for allergies and intolerances.
- [`condition`](hkfhirresourcetype/condition.md) — A type that identifies FHIR resources for a condition, problem, diagnosis, or other event.
- [`diagnosticReport`](hkfhirresourcetype/diagnosticreport.md) — A type that identifies FHIR resources for findings and interpretation of diagnostic tests.
- [`documentReference`](hkfhirresourcetype/documentreference.md) — A type that identifies FHIR resources for document references.
- [`immunization`](hkfhirresourcetype/immunization.md) — A type that identifies FHIR resources for the administration of vaccines.
- [`medicationOrder`](hkfhirresourcetype/medicationorder.md) — A type that identifies FHIR resources for prescriptions or other orders for medication.
- [`medicationDispense`](hkfhirresourcetype/medicationdispense.md) — A type that identifies FHIR resources for the delivery of medication (usually in response to a prescription).
- [`medicationStatement`](hkfhirresourcetype/medicationstatement.md) — A type that identifies FHIR resources for statements about medication taken by the patient.
- [`medicationRequest`](hkfhirresourcetype/medicationrequest.md) — A type that identifies FHIR resources for prescriptions or other orders or requests for medication.
- [`observation`](hkfhirresourcetype/observation.md) — A type that identifies FHIR resources for medical observations, including lab results and vital signs.
- [`procedure`](hkfhirresourcetype/procedure.md) — A type that identifies FHIR resources for procedures performed on the patient.
- [`coverage`](hkfhirresourcetype/coverage.md) — A type that identifies FHIR resources containing information about the user’s insurance coverage.

### Initializers

- [`init(rawValue:)`](hkfhirresourcetype/init(rawvalue_)~856649.md) — Returns a new resource type for the provided string.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing FHIR Data

- [`identifier`](hkfhirresource/identifier.md) — The value from the FHIR resource’s `id` field.
- [`fhirVersion`](hkfhirresource/fhirversion.md) — The FHIR version used by this resource.
- [`HKFHIRVersion`](hkfhirversion.md) — The FHIR version.
- [`resourceType`](hkfhirresource/resourcetype.md) — The value from the FHIR resource’s `resourceType` field.
- [`sourceURL`](hkfhirresource/sourceurl.md) — The full URL for the source of the FHIR resource.
- [`data`](hkfhirresource/data.md) — The JSON representation of the FHIR resource.
