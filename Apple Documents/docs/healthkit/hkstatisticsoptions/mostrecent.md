---
title: "mostRecent"
path: /documentation/healthkit/hkstatisticsoptions/mostrecent
url: https://developer.apple.com/documentation/healthkit/hkstatisticsoptions/mostrecent
kind: property
module: HealthKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# mostRecent

*Type Property*

An option indicating that the system returns the most recent quantity from the matching samples.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static var mostRecent: HKStatisticsOptions { get }
```

## See Also

### Constants

- [`separateBySource`](separatebysource.md) — An option indicating that the system calculates the specified statistics separately for each source.
- [`discreteAverage`](discreteaverage.md) — An option indicating that the system calculates the average quantity for the samples.
- [`discreteMin`](discretemin.md) — An option indicating that the system calculates the minimum quantity for the samples.
- [`discreteMax`](discretemax.md) — An option indicating that the system calculates the maximum quantity for the samples.
- [`cumulativeSum`](cumulativesum.md) — An option indicating that the system calculates the sum of all the quantities for the samples.
- [`duration`](duration.md) — An option indicating that the system calculates the total duration covering all the samples.
