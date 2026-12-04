---
title: "options"
path: /documentation/healthkit/hkstatisticscollectionquery/options
url: https://developer.apple.com/documentation/healthkit/hkstatisticscollectionquery/options
kind: property
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# options

*Instance Property*

A list of options that define the type of statistical calculations performed and the way in which data from multiple sources are merged.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
var options: HKStatisticsOptions { get }
```

## Discussion

For a list of valid options, see [`HKStatisticsOptions`](../hkstatisticsoptions.md).

## See Also

### Getting Property Data

- [`anchorDate`](anchordate.md) — The anchor date for the collection’s time intervals.
- [`intervalComponents`](intervalcomponents.md) — The date components that define the time interval for each statistics object in the collection.
