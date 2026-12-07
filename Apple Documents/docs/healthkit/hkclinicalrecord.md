---
title: "HKClinicalRecord"
path: /documentation/healthkit/hkclinicalrecord
url: https://developer.apple.com/documentation/healthkit/hkclinicalrecord
kind: class
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+"
---

# HKClinicalRecord

*Class*

A sample that stores a clinical record.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+

```swift
class HKClinicalRecord
```

## Mentioned in

- [Accessing Health Records](accessing-health-records.md)
- [Accessing Sample Data in the Simulator](accessing-sample-data-in-the-simulator.md)

## Overview

The clinical record stores information about a single condition, procedure, or result. While the record’s properties expose some high-level information, the  [`fhirResource`](hkclinicalrecord/fhirresource.md) property contains the underlying data from the user’s healthcare institution.

Note that the record inherits the [`HKSample`](hksample.md) class’s [`startDate`](hksample/startdate.md) and [`endDate`](hksample/enddate.md) properties. However, the system does not populate these properties with information from the FHIR data; instead, the [`startDate`](hksample/startdate.md) and [`endDate`](hksample/enddate.md) reflect the time and date when the system downloaded the FHIR data to the device.

## Topics

### Accessing Clinical Record Data

- [`clinicalType`](hkclinicalrecord/clinicaltype.md) — An identifier that indicates the type of record, such as an allergic reaction, a lab result, or a medical procedure.
- [`displayName`](hkclinicalrecord/displayname.md) — The primary display name as shown in the Health app.
- [`fhirResource`](hkclinicalrecord/fhirresource.md) — The Fast Healthcare Interoperability Resources (FHIR) data for this record.

## Relationships

### Inherits From

- [`HKSample`](hksample.md) — A HealthKit sample represents a piece of data associated with a start and end time.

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

### Related Documentation

- [`HKClinicalType`](hkclinicaltype.md) — A type that identifies samples that contain clinical record data.

### Medical records

- [Accessing Health Records](accessing-health-records.md) — Read clinical record data from the HealthKit store.
- [Accessing Sample Data in the Simulator](accessing-sample-data-in-the-simulator.md) — Set up sample accounts to build and test your app.
- [Accessing a User’s Clinical Records](accessing-a-user-s-clinical-records.md) — Request authorization to query HealthKit for a user’s clinical records and display them in your app.
- [Accessing Data from a SMART Health Card](accessing-data-from-a-smart-health-card.md) — Query for and validate a verifiable clinical record.
- [`HKFHIRResource`](hkfhirresource.md) — An object containing Fast Healthcare Interoperability Resources (FHIR) data.
- [`HKVerifiableClinicalRecord`](hkverifiableclinicalrecord.md) — A sample that represents the contents of a SMART Health Card or EU Digital COVID Certificate.
- [`HKVerifiableClinicalRecordSubject`](hkverifiableclinicalrecordsubject.md) — The subject associated with a signed clinical record.
- [`HKCDADocumentSample`](hkcdadocumentsample.md) — A Clinical Document Architecture (CDA) sample that stores a single document.
- [`HKDocumentSample`](hkdocumentsample.md) — An abstract class that represents a health document in the HealthKit store.
- [`CDA`](hkdocumenttypeidentifier/cda.md) — The CDA Document type identifier, used when requesting permission to read or share CDA documents.
- [`HKDocumentType`](hkdocumenttype.md) — A sample type used to create queries for documents.
