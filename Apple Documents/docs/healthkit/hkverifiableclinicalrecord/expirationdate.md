---
title: "expirationDate"
path: /documentation/healthkit/hkverifiableclinicalrecord/expirationdate
url: https://developer.apple.com/documentation/healthkit/hkverifiableclinicalrecord/expirationdate
kind: property
module: HealthKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS 1.0+"
---

# expirationDate

*Instance Property*

The date when the card expires.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS 1.0+

```swift
var expirationDate: Date? { get }
```

## See Also

### Reading Metadata

- [`issuedDate`](issueddate.md) — The date when the issuer created the card.
- [`relevantDate`](relevantdate.md) — A date relevant to this record, such as when the issuer administered a vaccine or performed a test.
- [`recordTypes`](recordtypes.md) — An array of strings representing the types of records contained in the card.
- [`sourceType`](sourcetype.md) — The source for the verifiable clinical record
- [`HKVerifiableClinicalRecordSourceType`](../hkverifiableclinicalrecordsourcetype.md) — The source type for the verifiable clinical record.
- [`itemNames`](itemnames.md) — A human-readable description of the card’s contents.
