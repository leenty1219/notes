---
title: "allAsleepValues"
path: /documentation/healthkit/hkcategoryvaluesleepanalysis/allasleepvalues
url: https://developer.apple.com/documentation/healthkit/hkcategoryvaluesleepanalysis/allasleepvalues
kind: property
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS, watchOS 9.0+"
---

# allAsleepValues

*Type Property*

A set of values that represents the possible stages of sleep.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS, watchOS 9.0+

```swift
static var allAsleepValues: Set<HKCategoryValueSleepAnalysis> { get }
```

## Discussion

This value includes [`asleep`](asleep.md), [`HKCategoryValueSleepAnalysis.asleepCore`](asleepcore.md), [`HKCategoryValueSleepAnalysis.asleepDeep`](asleepdeep.md), [`HKCategoryValueSleepAnalysis.asleepREM`](asleeprem.md), and [`HKCategoryValueSleepAnalysis.asleepUnspecified`](asleepunspecified.md).
