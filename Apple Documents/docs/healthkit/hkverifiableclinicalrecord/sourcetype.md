---
title: "sourceType"
path: /documentation/healthkit/hkverifiableclinicalrecord/sourcetype
url: https://developer.apple.com/documentation/healthkit/hkverifiableclinicalrecord/sourcetype
kind: property
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS 1.0+"
---

# sourceType

*Instance Property*

The source for the verifiable clinical record

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS 1.0+

```swift
var sourceType: HKVerifiableClinicalRecordSourceType? { get }
```

## Discussion

For a list of valid sources, see [`HKVerifiableClinicalRecordSourceType`](../hkverifiableclinicalrecordsourcetype.md).

## See Also

### Reading Metadata

- [`issuedDate`](issueddate.md) — The date when the issuer created the card.
- [`relevantDate`](relevantdate.md) — A date relevant to this record, such as when the issuer administered a vaccine or performed a test.
- [`expirationDate`](expirationdate.md) — The date when the card expires.
- [`recordTypes`](recordtypes.md) — An array of strings representing the types of records contained in the card.
- [`HKVerifiableClinicalRecordSourceType`](../hkverifiableclinicalrecordsourcetype.md) — The source type for the verifiable clinical record.
- [`itemNames`](itemnames.md) — A human-readable description of the card’s contents.
