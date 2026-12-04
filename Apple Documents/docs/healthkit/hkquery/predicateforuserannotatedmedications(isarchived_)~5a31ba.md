---
title: "predicateForUserAnnotatedMedications(isArchived:)"
path: /documentation/healthkit/hkquery/predicateforuserannotatedmedications(isarchived:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforuserannotatedmedications(isarchived:)
kind: method
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# predicateForUserAnnotatedMedications(isArchived:)

*Type Method*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
class func predicateForUserAnnotatedMedications(isArchived: Bool) -> NSPredicate
```

## Parameters

- `isArchived`: The archived status of the medication. Ex: True will match medications in the archived section in the Health App.

## Discussion

Creates a predicate for use with HKUserAnnotatedMedicationQuery.

Creates a query predicate that matches HKUserAnnotatedMedication objects that have the archived status specified.
