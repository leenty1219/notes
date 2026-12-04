---
title: "HKCDADocumentSample"
path: /documentation/healthkit/hkcdadocumentsample
url: https://developer.apple.com/documentation/healthkit/hkcdadocumentsample
kind: class
module: HealthKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+"
---

# HKCDADocumentSample

*Class*

A Clinical Document Architecture (CDA) sample that stores a single document.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+

```swift
class HKCDADocumentSample
```

## Overview

The sample’s `document` property contains an [`HKCDADocument`](hkcdadocument.md) object, representing the underlying XML document.

The [`HKCDADocumentSample`](hkcdadocumentsample.md) class is a concrete subclass of the [`HKDocumentSample`](hkdocumentsample.md) class. Document samples are immutable. HealthKit assigns the document’s properties when the sample is created. They cannot change. If you need to update a document in HealthKit, create a new document sample with the updated CDA document.

## Topics

### Creating CDA Samples

- [`init(data:start:end:metadata:)`](hkcdadocumentsample/init(data_start_end_metadata_)~ebe637.md) — Returns a CDA document sample containing the provided XML document and metadata.
- [`HKDetailedCDAValidationErrorKey`](hkdetailedcdavalidationerrorkey.md) — A key for accessing validation error information from an error object’s user information dictionary.

### Accessing the Document

- [`document`](hkcdadocumentsample/document.md) — The CDA document.
- [`HKCDADocument`](hkcdadocument.md) — An object representing a Clinical Document Architecture (CDA) document in HealthKit.

### Accessing Validation Errors

- [`HKDetailedCDAValidationErrorKey`](hkdetailedcdavalidationerrorkey.md) — A key for accessing validation error information from an error object’s user information dictionary.

### Specifying Predicate Key Paths

- [`HKPredicateKeyPathCDAAuthorName`](hkpredicatekeypathcdaauthorname.md) — The key path for accessing the author’s name inside a predicate format string.
- [`HKPredicateKeyPathCDACustodianName`](hkpredicatekeypathcdacustodianname.md) — The key path for accessing the custodian’s name inside a predicate format string.
- [`HKPredicateKeyPathCDAPatientName`](hkpredicatekeypathcdapatientname.md) — The key path for accessing the patient’s name inside a predicate format string.
- [`HKPredicateKeyPathCDATitle`](hkpredicatekeypathcdatitle.md) — The key path for accessing the document’s title inside a predicate format string.

### Initializers

- [`init(data:startDate:endDate:metadata:)`](hkcdadocumentsample/init(data_startdate_enddate_metadata_)~3e97f7.md)

## Relationships

### Inherits From

- [`HKDocumentSample`](hkdocumentsample.md) — An abstract class that represents a health document in the HealthKit store.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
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
- [`HKFHIRResource`](hkfhirresource.md) — An object containing Fast Healthcare Interoperability Resources (FHIR) data.
- [`HKVerifiableClinicalRecord`](hkverifiableclinicalrecord.md) — A sample that represents the contents of a SMART Health Card or EU Digital COVID Certificate.
- [`HKVerifiableClinicalRecordSubject`](hkverifiableclinicalrecordsubject.md) — The subject associated with a signed clinical record.
- [`HKDocumentSample`](hkdocumentsample.md) — An abstract class that represents a health document in the HealthKit store.
- [`CDA`](hkdocumenttypeidentifier/cda.md) — The CDA Document type identifier, used when requesting permission to read or share CDA documents.
- [`HKDocumentType`](hkdocumenttype.md) — A sample type used to create queries for documents.
