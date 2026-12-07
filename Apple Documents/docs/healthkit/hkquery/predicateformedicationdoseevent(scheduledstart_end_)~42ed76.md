---
title: "predicateForMedicationDoseEvent(scheduledStart:end:)"
path: /documentation/healthkit/hkquery/predicateformedicationdoseevent(scheduledstart:end:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateformedicationdoseevent(scheduledstart:end:)
kind: method
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# predicateForMedicationDoseEvent(scheduledStart:end:)

*Type Method*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
class func predicateForMedicationDoseEvent(scheduledStart startDate: Date?, end endDate: Date?) -> NSPredicate
```

## Parameters

- `startDate`: The beginning of the window for scheduled dates of any medication dose event to match.
- `endDate`: The beginning of the window for scheduled dates of any medication dose event to match.

## Discussion

Creates a predicate for use with HKQuery subclasses.

Creates a query predicate that matches HKMedicationDoseEvent samples that have a scheduled date within a window of scheduled times. If nil is provided to either parameter, the respective side of the window is unbound.
