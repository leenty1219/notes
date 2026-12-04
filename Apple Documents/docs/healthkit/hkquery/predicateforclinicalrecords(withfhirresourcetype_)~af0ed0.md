---
title: "predicateForClinicalRecords(withFHIRResourceType:)"
path: /documentation/healthkit/hkquery/predicateforclinicalrecords(withfhirresourcetype:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforclinicalrecords(withfhirresourcetype:)
kind: method
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+"
---

# predicateForClinicalRecords(withFHIRResourceType:)

*Type Method*

Returns a predicate for a specific FHIR type.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+

```swift
class func predicateForClinicalRecords(withFHIRResourceType resourceType: HKFHIRResourceType) -> NSPredicate
```

## Mentioned in

- [Accessing Health Records](../accessing-health-records.md)

## See Also

### Creating clinical record predicates

- [`predicateForClinicalRecords(from:fhirResourceType:identifier:)`](predicateforclinicalrecords(from_fhirresourcetype_identifier_)~2f5806.md) — Returns a predicate for a specific FHIR resource.
- [`predicateForVerifiableClinicalRecords(withRelevantDateWithin:)`](predicateforverifiableclinicalrecords(withrelevantdatewithin_)~69c051.md) — Returns a predicate that finds verifiable health records with a relevant date within the specified range.
