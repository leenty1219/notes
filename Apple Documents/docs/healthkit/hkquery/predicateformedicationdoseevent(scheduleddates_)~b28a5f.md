---
title: "predicateForMedicationDoseEvent(scheduledDates:)"
path: /documentation/healthkit/hkquery/predicateformedicationdoseevent(scheduleddates:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateformedicationdoseevent(scheduleddates:)
kind: method
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# predicateForMedicationDoseEvent(scheduledDates:)

*Type Method*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
class func predicateForMedicationDoseEvent(scheduledDates: Set<Date>) -> NSPredicate
```

## Parameters

- `scheduledDates`: The exact scheduled dates of any medication dose event to match.

## Discussion

Creates a predicate for use with HKQuery subclasses.

Creates a query predicate that matches HKMedicationDoseEvent samples that have any of the exact scheduled dates specified.
