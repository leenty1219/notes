---
title: "predicateForMedicationDoseEvent(status:)"
path: /documentation/healthkit/hkquery/predicateformedicationdoseevent(status:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateformedicationdoseevent(status:)
kind: method
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# predicateForMedicationDoseEvent(status:)

*Type Method*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
class func predicateForMedicationDoseEvent(status: HKMedicationDoseEvent.LogStatus) -> NSPredicate
```

## Parameters

- `status`: The logged status of the medication dose event to match.

## Discussion

Creates a predicate for use with HKQuery subclasses.

Creates a query predicate that matches HKMedicationDoseEvent samples that have the status specified.
