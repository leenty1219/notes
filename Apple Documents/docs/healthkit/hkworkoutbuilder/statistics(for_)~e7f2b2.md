---
title: "statistics(for:)"
path: /documentation/healthkit/hkworkoutbuilder/statistics(for:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/statistics(for:)
kind: method
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+"
---

# statistics(for:)

*Instance Method*

Returns the statistics calculated for matching samples added to the workout.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+

```swift
func statistics(for quantityType: HKQuantityType) -> HKStatistics?
```

## Mentioned in

- [Running workout sessions](../running-workout-sessions.md)

## See Also

### Associating samples with the workout

- [`add(_:completion:)`](add(__completion_)~03431d.md) — Adds a sample to be associated with the workout.
- [`seriesBuilder(for:)`](seriesbuilder(for_)~e1ef5a.md) — Returns the series builder for the specified type, creating a new builder, if necessary.
