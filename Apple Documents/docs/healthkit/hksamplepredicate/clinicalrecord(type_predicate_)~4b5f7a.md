---
title: "clinicalRecord(type:predicate:)"
path: /documentation/healthkit/hksamplepredicate/clinicalrecord(type:predicate:)
url: https://developer.apple.com/documentation/healthkit/hksamplepredicate/clinicalrecord(type:predicate:)
kind: method
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS"
---

# clinicalRecord(type:predicate:)

*Type Method*

Returns a sample predicate that matches clinical record samples.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS

```swift
static func clinicalRecord(type clinicalType: HKClinicalType, predicate: NSPredicate? = nil) -> HKSamplePredicate<HKClinicalRecord>
```

## Parameters

- `clinicalType`: A type that matches samples that contain clinical record data.
- `predicate`: An optional predicate that further restricts the results that the query returns.

## Discussion

Use this method to create an [`HKSamplePredicate`](../hksamplepredicate.md) instance that you can use to query for [`HKClinicalRecord`](../hkclinicalrecord.md) objects.

## See Also

### Creating Sample Predicates

- [`audiogram(_:)`](audiogram(__)~6cfb62.md) — Returns a sample predicate that matches audiogram samples.
- [`categorySample(type:predicate:)`](categorysample(type_predicate_)~7ad610.md) — Returns a sample predicate that matches category samples.
- [`correlation(type:predicate:)`](correlation(type_predicate_)~40456e.md) — Returns a sample predicate that matches samples that contain correlated data.
- [`electrocardiogram(_:)`](electrocardiogram(__)~5cffbf.md) — Returns a sample predicate that matches electrocardiogram samples.
- [`heartbeatSeries(_:)`](heartbeatseries(__)~c045da.md) — Returns a sample predicate that matches heartbeat series samples.
- [`quantitySample(type:predicate:)`](quantitysample(type_predicate_)~438973.md) — Returns a sample predicate that matches quantity samples.
- [`sample(type:predicate:)`](sample(type_predicate_)~239200.md) — Returns a sample predicate that matches samples.
- [`visionPrescription(_:)`](visionprescription(__)~8fa576.md) — Returns a predicate that matches prescription samples.
- [`workout(_:)`](workout(__)~85ae88.md) — Returns a sample predicate that matches workout samples.
- [`workoutRoute(_:)`](workoutroute(__)~ba577c.md) — Returns a sample predicate that matches samples containing workout route data.
