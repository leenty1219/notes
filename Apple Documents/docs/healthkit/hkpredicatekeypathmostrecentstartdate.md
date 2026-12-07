---
title: "HKPredicateKeyPathMostRecentStartDate"
path: /documentation/healthkit/hkpredicatekeypathmostrecentstartdate
url: https://developer.apple.com/documentation/healthkit/hkpredicatekeypathmostrecentstartdate
kind: var
module: HealthKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# HKPredicateKeyPathMostRecentStartDate

*Global Variable*

The key path for the start date of the sample’s most recent quantity.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let HKPredicateKeyPathMostRecentStartDate: String
```

## Discussion

Use this constant whenever you want to include a sample’s quantity in a predicate format string. Add a `%K` placeholder to the format string, and then pass this constant as an argument.

## See Also

### Specifying Predicate Key Paths

- [`HKPredicateKeyPathMin`](hkpredicatekeypathmin.md) — The key path for the sample’s minimum quantity.
- [`HKPredicateKeyPathAverage`](hkpredicatekeypathaverage.md) — The key path for the sample’s average quantity.
- [`HKPredicateKeyPathMax`](hkpredicatekeypathmax.md) — The key path for the sample’s maximum quantity.
- [`HKPredicateKeyPathMostRecent`](hkpredicatekeypathmostrecent.md) — The key path for the sample’s most recent quantity.
- [`HKPredicateKeyPathMostRecentEndDate`](hkpredicatekeypathmostrecentenddate.md) — The key path for the end date of the sample’s most recent quantity.
- [`HKPredicateKeyPathMostRecentDuration`](hkpredicatekeypathmostrecentduration.md) — A key path for the duration of the sample’s most recent quantity.
