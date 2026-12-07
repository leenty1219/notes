---
title: "HKCategoryValueSleepAnalysis.asleepDeep"
path: /documentation/healthkit/hkcategoryvaluesleepanalysis/asleepdeep
url: https://developer.apple.com/documentation/healthkit/hkcategoryvaluesleepanalysis/asleepdeep
kind: case
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# HKCategoryValueSleepAnalysis.asleepDeep

*Case*

The user is in deep sleep.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
case asleepDeep
```

## Discussion

This value corresponds to stage N3 of the American Academy of Sleep Medicine’s scoring model.

## See Also

### Values for Tracking Sleep States

- [`HKCategoryValueSleepAnalysis.awake`](awake.md) — The user is awake.
- [`HKCategoryValueSleepAnalysis.asleepCore`](asleepcore.md) — The user is in light or intermediate sleep.
- [`HKCategoryValueSleepAnalysis.asleepREM`](asleeprem.md) — The user is in REM sleep.
- [`HKCategoryValueSleepAnalysis.asleepUnspecified`](asleepunspecified.md) — The user is asleep, but the specific stage isn’t known.
