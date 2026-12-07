---
title: "discreteMostRecent"
path: /documentation/healthkit/hkstatisticsoptions/discretemostrecent
url: https://developer.apple.com/documentation/healthkit/hkstatisticsoptions/discretemostrecent
kind: property
module: HealthKit
platforms: "iOS 12.0+ (deprecated 13.0), iPadOS 12.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 13.0+, visionOS 1.0+ (deprecated 1.0), watchOS 5.0+ (deprecated 6.0)"
---

# discreteMostRecent

*Type Property*

An option indicating that the system returns the most recent quantity from the matching samples.

**Availability:** iOS 12.0+ (deprecated 13.0), iPadOS 12.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 13.0+, visionOS 1.0+ (deprecated 1.0), watchOS 5.0+ (deprecated 6.0)

```swift
static var discreteMostRecent: HKStatisticsOptions { get }
```

## See Also

### Related Documentation

- [`mostRecentQuantity()`](../hkstatistics/mostrecentquantity().md) — Returns the most recent value from all the samples that match the query.
- [`mostRecentQuantity(for:)`](../hkstatistics/mostrecentquantity(for_)~f3c956.md) — Returns the most recent value from all the samples that match the query and were created by the specified source.
- [`mostRecentQuantityDateInterval()`](../hkstatistics/mostrecentquantitydateinterval().md) — Returns the date interval of the most recent sample that matches the query.
- [`mostRecentQuantityDateInterval(for:)`](../hkstatistics/mostrecentquantitydateinterval(for_)~88433d.md) — Returns the date interval of the most recent sample that matches the query and was created by the specified source.
