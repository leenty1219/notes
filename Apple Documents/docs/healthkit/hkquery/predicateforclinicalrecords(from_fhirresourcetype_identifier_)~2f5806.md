---
title: "predicateForClinicalRecords(from:fhirResourceType:identifier:)"
path: /documentation/healthkit/hkquery/predicateforclinicalrecords(from:fhirresourcetype:identifier:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforclinicalrecords(from:fhirresourcetype:identifier:)
kind: method
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+"
---

# predicateForClinicalRecords(from:fhirResourceType:identifier:)

*Type Method*

Returns a predicate for a specific FHIR resource.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+

```swift
class func predicateForClinicalRecords(from source: HKSource, fhirResourceType resourceType: HKFHIRResourceType, identifier: String) -> NSPredicate
```

## Mentioned in

- [Accessing Health Records](../accessing-health-records.md)

## Discussion

The FHIR resource identifier is only unique for a particular resource type from a given source. To uniquely identify a FHIR resource, you must compare the identifier, the resource type, and the source.

## See Also

### Creating clinical record predicates

- [`predicateForClinicalRecords(withFHIRResourceType:)`](predicateforclinicalrecords(withfhirresourcetype_)~af0ed0.md) — Returns a predicate for a specific FHIR type.
- [`predicateForVerifiableClinicalRecords(withRelevantDateWithin:)`](predicateforverifiableclinicalrecords(withrelevantdatewithin_)~69c051.md) — Returns a predicate that finds verifiable health records with a relevant date within the specified range.
