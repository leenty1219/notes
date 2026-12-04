---
title: "allStatistics"
path: /documentation/healthkit/hkworkoutbuilder/allstatistics
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/allstatistics
kind: property
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# allStatistics

*Instance Property*

A dictionary that contains all the statistics for the workout builder.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
var allStatistics: [HKQuantityType : HKStatistics] { get }
```

## Discussion

HealthKit calculates an [`HKStatistics`](../hkstatistics.md) object for each [`HKQuantityType`](../hkquantitytype.md), based on the [`HKQuantitySample`](../hkquantitysample.md) objects collected by the workout builder.
