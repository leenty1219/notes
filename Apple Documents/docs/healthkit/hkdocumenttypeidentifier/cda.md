---
title: "CDA"
path: /documentation/healthkit/hkdocumenttypeidentifier/cda
url: https://developer.apple.com/documentation/healthkit/hkdocumenttypeidentifier/cda
kind: property
module: HealthKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+"
---

# CDA

*Type Property*

The CDA Document type identifier, used when requesting permission to read or share CDA documents.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+

```swift
static let CDA: HKDocumentTypeIdentifier
```

## See Also

### Medical records

- [Accessing Health Records](../accessing-health-records.md) — Read clinical record data from the HealthKit store.
- [Accessing Sample Data in the Simulator](../accessing-sample-data-in-the-simulator.md) — Set up sample accounts to build and test your app.
- [Accessing a User’s Clinical Records](../accessing-a-user-s-clinical-records.md) — Request authorization to query HealthKit for a user’s clinical records and display them in your app.
- [Accessing Data from a SMART Health Card](../accessing-data-from-a-smart-health-card.md) — Query for and validate a verifiable clinical record.
- [`HKClinicalRecord`](../hkclinicalrecord.md) — A sample that stores a clinical record.
- [`HKFHIRResource`](../hkfhirresource.md) — An object containing Fast Healthcare Interoperability Resources (FHIR) data.
- [`HKVerifiableClinicalRecord`](../hkverifiableclinicalrecord.md) — A sample that represents the contents of a SMART Health Card or EU Digital COVID Certificate.
- [`HKVerifiableClinicalRecordSubject`](../hkverifiableclinicalrecordsubject.md) — The subject associated with a signed clinical record.
- [`HKCDADocumentSample`](../hkcdadocumentsample.md) — A Clinical Document Architecture (CDA) sample that stores a single document.
- [`HKDocumentSample`](../hkdocumentsample.md) — An abstract class that represents a health document in the HealthKit store.
- [`HKDocumentType`](../hkdocumenttype.md) — A sample type used to create queries for documents.
