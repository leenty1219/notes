---
title: "Accessing Data from a SMART Health Card"
path: /documentation/healthkit/accessing-data-from-a-smart-health-card
url: https://developer.apple.com/documentation/healthkit/accessing-data-from-a-smart-health-card
kind: sampleCode
module: HealthKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, Xcode 13.3+"
---

# Accessing Data from a SMART Health Card

*Sample Code*

Query for and validate a verifiable clinical record.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, Xcode 13.3+

## Overview

> **Note**
>
> This sample code project is associated with WWDC21 session [10089: Explore Verifiable Health Records](https://developer.apple.com/wwdc21/10089/).

### Configure the Sample Code Project

Before you run the sample code project in Xcode:

- In Simulator, open Safari, and navigate to `https://spec.smarthealth.cards/examples/`.
- Download one of the SMART Health Cards (like `example-00-e-file.smart-health-card`).
- After the file downloads, tap the download arrow, then select Downloads from the pop-up menu. You can also find the downloaded SMART Health Cards in Files (Browse > On My iPhone > Downloads).
- Select the health card, and follow the instructions to add the card to Health.

## See Also

### Medical records

- [Accessing Health Records](accessing-health-records.md) — Read clinical record data from the HealthKit store.
- [Accessing Sample Data in the Simulator](accessing-sample-data-in-the-simulator.md) — Set up sample accounts to build and test your app.
- [Accessing a User’s Clinical Records](accessing-a-user-s-clinical-records.md) — Request authorization to query HealthKit for a user’s clinical records and display them in your app.
- [`HKClinicalRecord`](hkclinicalrecord.md) — A sample that stores a clinical record.
- [`HKFHIRResource`](hkfhirresource.md) — An object containing Fast Healthcare Interoperability Resources (FHIR) data.
- [`HKVerifiableClinicalRecord`](hkverifiableclinicalrecord.md) — A sample that represents the contents of a SMART Health Card or EU Digital COVID Certificate.
- [`HKVerifiableClinicalRecordSubject`](hkverifiableclinicalrecordsubject.md) — The subject associated with a signed clinical record.
- [`HKCDADocumentSample`](hkcdadocumentsample.md) — A Clinical Document Architecture (CDA) sample that stores a single document.
- [`HKDocumentSample`](hkdocumentsample.md) — An abstract class that represents a health document in the HealthKit store.
- [`CDA`](hkdocumenttypeidentifier/cda.md) — The CDA Document type identifier, used when requesting permission to read or share CDA documents.
- [`HKDocumentType`](hkdocumenttype.md) — A sample type used to create queries for documents.
