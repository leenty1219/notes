---
title: "statistics(for:)"
path: /documentation/healthkit/hkstatisticscollection/statistics(for:)
url: https://developer.apple.com/documentation/healthkit/hkstatisticscollection/statistics(for:)
kind: method
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# statistics(for:)

*Instance Method*

Returns the statistics object for the time interval that contains the provided date.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
func statistics(for date: Date) -> HKStatistics?
```

## Parameters

- `date`: The target date.

## Return Value

A statistics object for the time interval containing the provided date. If there are no samples for the selected time interval, the statistics object has a `nil`-valued quantity.

## See Also

### Accessing Statistics Collections

- [`statistics()`](statistics().md) — Returns an array of statistics objects representing the populated time intervals covered by the statistics collection query.
- [`enumerateStatistics(from:to:with:)`](enumeratestatistics(from_to_with_)~3cd212.md) — Enumerates the statistics objects for all the time intervals from the start date until the end date.
