---
title: "recordTypes"
path: /documentation/healthkit/hkverifiableclinicalrecord/recordtypes
url: https://developer.apple.com/documentation/healthkit/hkverifiableclinicalrecord/recordtypes
kind: property
module: HealthKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS 1.0+"
---

# recordTypes

*Instance Property*

An array of strings representing the types of records contained in the card.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS 1.0+

```swift
var recordTypes: [String] { get }
```

## See Also

### Reading Metadata

- [`issuedDate`](issueddate.md) — The date when the issuer created the card.
- [`relevantDate`](relevantdate.md) — A date relevant to this record, such as when the issuer administered a vaccine or performed a test.
- [`expirationDate`](expirationdate.md) — The date when the card expires.
- [`sourceType`](sourcetype.md) — The source for the verifiable clinical record
- [`HKVerifiableClinicalRecordSourceType`](../hkverifiableclinicalrecordsourcetype.md) — The source type for the verifiable clinical record.
- [`itemNames`](itemnames.md) — A human-readable description of the card’s contents.
