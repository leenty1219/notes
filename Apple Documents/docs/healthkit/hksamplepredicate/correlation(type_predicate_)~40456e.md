---
title: "correlation(type:predicate:)"
path: /documentation/healthkit/hksamplepredicate/correlation(type:predicate:)
url: https://developer.apple.com/documentation/healthkit/hksamplepredicate/correlation(type:predicate:)
kind: method
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# correlation(type:predicate:)

*Type Method*

Returns a sample predicate that matches samples that contain correlated data.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
static func correlation(type correlationType: HKCorrelationType, predicate: NSPredicate? = nil) -> HKSamplePredicate<HKCorrelation>
```

## Parameters

- `correlationType`: A type that matches samples that contain a set of subsamples.
- `predicate`: An optional predicate that further restricts the results that the query returns.

## Discussion

Use this method to create an [`HKSamplePredicate`](../hksamplepredicate.md) instance that you can use to query for [`HKCorrelation`](../hkcorrelation.md) objects.

## See Also

### Creating Sample Predicates

- [`audiogram(_:)`](audiogram(__)~6cfb62.md) — Returns a sample predicate that matches audiogram samples.
- [`categorySample(type:predicate:)`](categorysample(type_predicate_)~7ad610.md) — Returns a sample predicate that matches category samples.
- [`clinicalRecord(type:predicate:)`](clinicalrecord(type_predicate_)~4b5f7a.md) — Returns a sample predicate that matches clinical record samples.
- [`electrocardiogram(_:)`](electrocardiogram(__)~5cffbf.md) — Returns a sample predicate that matches electrocardiogram samples.
- [`heartbeatSeries(_:)`](heartbeatseries(__)~c045da.md) — Returns a sample predicate that matches heartbeat series samples.
- [`quantitySample(type:predicate:)`](quantitysample(type_predicate_)~438973.md) — Returns a sample predicate that matches quantity samples.
- [`sample(type:predicate:)`](sample(type_predicate_)~239200.md) — Returns a sample predicate that matches samples.
- [`visionPrescription(_:)`](visionprescription(__)~8fa576.md) — Returns a predicate that matches prescription samples.
- [`workout(_:)`](workout(__)~85ae88.md) — Returns a sample predicate that matches workout samples.
- [`workoutRoute(_:)`](workoutroute(__)~ba577c.md) — Returns a sample predicate that matches samples containing workout route data.
