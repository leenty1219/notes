---
title: "separateBySource"
path: /documentation/healthkit/hkstatisticsoptions/separatebysource
url: https://developer.apple.com/documentation/healthkit/hkstatisticsoptions/separatebysource
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# separateBySource

*Type Property*

An option indicating that the system calculates the specified statistics separately for each source.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var separateBySource: HKStatisticsOptions { get }
```

## See Also

### Constants

- [`discreteAverage`](discreteaverage.md) — An option indicating that the system calculates the average quantity for the samples.
- [`discreteMin`](discretemin.md) — An option indicating that the system calculates the minimum quantity for the samples.
- [`discreteMax`](discretemax.md) — An option indicating that the system calculates the maximum quantity for the samples.
- [`cumulativeSum`](cumulativesum.md) — An option indicating that the system calculates the sum of all the quantities for the samples.
- [`mostRecent`](mostrecent.md) — An option indicating that the system returns the most recent quantity from the matching samples.
- [`duration`](duration.md) — An option indicating that the system calculates the total duration covering all the samples.
