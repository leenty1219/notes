---
title: "sample(type:predicate:)"
path: /documentation/healthkit/hksamplepredicate/sample(type:predicate:)
url: https://developer.apple.com/documentation/healthkit/hksamplepredicate/sample(type:predicate:)
kind: method
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# sample(type:predicate:)

*Type Method*

Returns a sample predicate that matches samples.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
static func sample(type sampleType: HKSampleType, predicate: NSPredicate? = nil) -> HKSamplePredicate<HKSample>
```

## Parameters

- `sampleType`: A type that matches samples.
- `predicate`: An optional predicate that further restricts the results that the query returns.

## Discussion

Use this method to create an [`HKSamplePredicate`](../hksamplepredicate.md) instance that you can use to query for a heterogenous set of sample types.

```swift
let stepType = HKQuantityType(.stepCount)
// Normally, you'd create a quantity predicate for step counts.
let stepPredicate = HKSamplePredicate.sample(type: stepType)

let highHeartRateType = HKCategoryType(.highHeartRateEvent)
// Normally, you'd create a category predicate for high heart rate events.
let highHeartRatePredicate = HKSamplePredicate.sample(type: highHeartRateType)

// By using sample predicates, you can query for different sample types.
let descriptor = HKSampleQueryDescriptor(
    predicates: [stepPredicate, highHeartRatePredicate],
    sortDescriptors: [],
    limit: 10)

// However, the results are an array of HKSample objects.
// You'll need to downcast them to access the data.
let results = try await descriptor.result(for: store)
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
- [`visionPrescription(_:)`](visionprescription(__)~8fa576.md) — Returns a predicate that matches prescription samples.
- [`workout(_:)`](workout(__)~85ae88.md) — Returns a sample predicate that matches workout samples.
- [`workoutRoute(_:)`](workoutroute(__)~ba577c.md) — Returns a sample predicate that matches samples containing workout route data.
