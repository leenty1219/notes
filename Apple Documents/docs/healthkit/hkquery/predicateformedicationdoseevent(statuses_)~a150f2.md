---
title: "predicateForMedicationDoseEvent(statuses:)"
path: /documentation/healthkit/hkquery/predicateformedicationdoseevent(statuses:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateformedicationdoseevent(statuses:)
kind: method
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# predicateForMedicationDoseEvent(statuses:)

*Type Method*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
class func predicateForMedicationDoseEvent(statuses: Set<NSNumber>) -> NSPredicate
```

## Parameters

- `statuses`: The logged statuses of the medication dose event to match.

## Discussion

Creates a predicate for use with HKQuery subclasses.

Creates a query predicate that matches HKMedicationDoseEvent samples that have any of the statuses specified.
