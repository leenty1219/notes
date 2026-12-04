---
title: "predicateForVerifiableClinicalRecords(withRelevantDateWithin:)"
path: /documentation/healthkit/hkquery/predicateforverifiableclinicalrecords(withrelevantdatewithin:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforverifiableclinicalrecords(withrelevantdatewithin:)
kind: method
module: HealthKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS 1.0+, watchOS 8.0+"
---

# predicateForVerifiableClinicalRecords(withRelevantDateWithin:)

*Type Method*

Returns a predicate that finds verifiable health records with a relevant date within the specified range.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS 1.0+, watchOS 8.0+

```swift
class func predicateForVerifiableClinicalRecords(withRelevantDateWithin dateInterval: DateInterval) -> NSPredicate
```

## Parameters

- `dateInterval`: The start and end date for the predicate.

## Discussion

The resulting predicate matches [`HKVerifiableClinicalRecord`](../hkverifiableclinicalrecord.md) instances that have a [`relevantDate`](../hkverifiableclinicalrecord/relevantdate.md) property within the specified date interval.

## See Also

### Creating clinical record predicates

- [`predicateForClinicalRecords(from:fhirResourceType:identifier:)`](predicateforclinicalrecords(from_fhirresourcetype_identifier_)~2f5806.md) — Returns a predicate for a specific FHIR resource.
- [`predicateForClinicalRecords(withFHIRResourceType:)`](predicateforclinicalrecords(withfhirresourcetype_)~af0ed0.md) — Returns a predicate for a specific FHIR type.
