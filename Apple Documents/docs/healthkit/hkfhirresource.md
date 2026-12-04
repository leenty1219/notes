---
title: "HKFHIRResource"
path: /documentation/healthkit/hkfhirresource
url: https://developer.apple.com/documentation/healthkit/hkfhirresource
kind: class
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+"
---

# HKFHIRResource

*Class*

An object containing Fast Healthcare Interoperability Resources (FHIR) data.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+

```swift
class HKFHIRResource
```

## Mentioned in

- [Accessing Health Records](accessing-health-records.md)

## Topics

### Accessing FHIR Data

- [`identifier`](hkfhirresource/identifier.md) — The value from the FHIR resource’s `id` field.
- [`fhirVersion`](hkfhirresource/fhirversion.md) — The FHIR version used by this resource.
- [`HKFHIRVersion`](hkfhirversion.md) — The FHIR version.
- [`resourceType`](hkfhirresource/resourcetype.md) — The value from the FHIR resource’s `resourceType` field.
- [`HKFHIRResourceType`](hkfhirresourcetype.md) — The FHIR resource types supported in HealthKit.
- [`sourceURL`](hkfhirresource/sourceurl.md) — The full URL for the source of the FHIR resource.
- [`data`](hkfhirresource/data.md) — The JSON representation of the FHIR resource.

### Initializers

- [`init(coder:)`](hkfhirresource/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Medical records

- [Accessing Health Records](accessing-health-records.md) — Read clinical record data from the HealthKit store.
- [Accessing Sample Data in the Simulator](accessing-sample-data-in-the-simulator.md) — Set up sample accounts to build and test your app.
- [Accessing a User’s Clinical Records](accessing-a-user-s-clinical-records.md) — Request authorization to query HealthKit for a user’s clinical records and display them in your app.
- [Accessing Data from a SMART Health Card](accessing-data-from-a-smart-health-card.md) — Query for and validate a verifiable clinical record.
- [`HKClinicalRecord`](hkclinicalrecord.md) — A sample that stores a clinical record.
- [`HKVerifiableClinicalRecord`](hkverifiableclinicalrecord.md) — A sample that represents the contents of a SMART Health Card or EU Digital COVID Certificate.
- [`HKVerifiableClinicalRecordSubject`](hkverifiableclinicalrecordsubject.md) — The subject associated with a signed clinical record.
- [`HKCDADocumentSample`](hkcdadocumentsample.md) — A Clinical Document Architecture (CDA) sample that stores a single document.
- [`HKDocumentSample`](hkdocumentsample.md) — An abstract class that represents a health document in the HealthKit store.
- [`CDA`](hkdocumenttypeidentifier/cda.md) — The CDA Document type identifier, used when requesting permission to read or share CDA documents.
- [`HKDocumentType`](hkdocumenttype.md) — A sample type used to create queries for documents.
