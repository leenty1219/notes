---
title: "visionPrescription(_:)"
path: /documentation/healthkit/hksamplepredicate/visionprescription(_:)
url: https://developer.apple.com/documentation/healthkit/hksamplepredicate/visionprescription(_:)
kind: method
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS, watchOS 9.0+"
---

# visionPrescription(_:)

*Type Method*

Returns a predicate that matches prescription samples.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS, watchOS 9.0+

```swift
static func visionPrescription(_ predicate: NSPredicate? = nil) -> HKSamplePredicate<HKVisionPrescription>
```

## Parameters

- `predicate`: A predicate that further filters the matching prescriptions.

## Discussion

Use this method to create a predicate that matches vision prescriptions.

```swift
// Create a predicate that matches samples stored today.
let end = Date()
let start = Calendar.current.startOfDay(for: Date())
let datePredicate = HKQuery.predicateForSamples(withStart: start, end: end)

// Create a predicate that matches vision prescriptions samples stored today.
let predicate = HKSamplePredicate.visionPrescription(datePredicate)
```

## See Also

### Creating Sample Predicates

- [`audiogram(_:)`](audiogram(__)~6cfb62.md) — Returns a sample predicate that matches audiogram samples.
- [`categorySample(type:predicate:)`](categorysample(type_predicate_)~7ad610.md) — Returns a sample predicate that matches category samples.
- [`clinicalRecord(type:predicate:)`](clinicalrecord(type_predicate_)~4b5f7a.md) — Returns a sample predicate that matches clinical record samples.
- [`correlation(type:predicate:)`](correlation(type_predicate_)~40456e.md) — Returns a sample predicate that matches samples that contain correlated data.
- [`electrocardiogram(_:)`](electrocardiogram(__)~5cffbf.md) — Returns a sample predicate that matches electrocardiogram samples.
- [`heartbeatSeries(_:)`](heartbeatseries(__)~c045da.md) — Returns a sample predicate that matches heartbeat series samples.
- [`quantitySample(type:predicate:)`](quantitysample(type_predicate_)~438973.md) — Returns a sample predicate that matches quantity samples.
- [`sample(type:predicate:)`](sample(type_predicate_)~239200.md) — Returns a sample predicate that matches samples.
- [`workout(_:)`](workout(__)~85ae88.md) — Returns a sample predicate that matches workout samples.
- [`workoutRoute(_:)`](workoutroute(__)~ba577c.md) — Returns a sample predicate that matches samples containing workout route data.
