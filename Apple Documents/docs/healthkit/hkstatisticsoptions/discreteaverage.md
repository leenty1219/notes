---
title: "discreteAverage"
path: /documentation/healthkit/hkstatisticsoptions/discreteaverage
url: https://developer.apple.com/documentation/healthkit/hkstatisticsoptions/discreteaverage
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# discreteAverage

*Type Property*

An option indicating that the system calculates the average quantity for the samples.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var discreteAverage: HKStatisticsOptions { get }
```

## See Also

### Constants

- [`separateBySource`](separatebysource.md) — An option indicating that the system calculates the specified statistics separately for each source.
- [`discreteMin`](discretemin.md) — An option indicating that the system calculates the minimum quantity for the samples.
- [`discreteMax`](discretemax.md) — An option indicating that the system calculates the maximum quantity for the samples.
- [`cumulativeSum`](cumulativesum.md) — An option indicating that the system calculates the sum of all the quantities for the samples.
- [`mostRecent`](mostrecent.md) — An option indicating that the system returns the most recent quantity from the matching samples.
- [`duration`](duration.md) — An option indicating that the system calculates the total duration covering all the samples.
