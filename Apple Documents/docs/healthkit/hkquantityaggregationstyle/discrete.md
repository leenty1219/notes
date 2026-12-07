---
title: "discrete"
path: /documentation/healthkit/hkquantityaggregationstyle/discrete
url: https://developer.apple.com/documentation/healthkit/hkquantityaggregationstyle/discrete
kind: property
module: HealthKit
platforms: "iOS 8.0+ (deprecated 13.0), iPadOS 8.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 13.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)"
---

# discrete

*Type Property*

Discrete samples may be averaged over time.

**Availability:** iOS 8.0+ (deprecated 13.0), iPadOS 8.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 13.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)

```swift
static var discrete: HKQuantityAggregationStyle { get }
```

## Discussion

You typically use discrete types to monitor the change in the value over time. For example, body mass, heart rate, temperature, and respiratory rate are all discrete quantity types. You can also query for the minimum or maximum value in a given time period.
