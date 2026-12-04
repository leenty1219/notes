---
title: "seriesBuilder(for:)"
path: /documentation/healthkit/hkworkoutbuilder/seriesbuilder(for:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/seriesbuilder(for:)
kind: method
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+"
---

# seriesBuilder(for:)

*Instance Method*

Returns the series builder for the specified type, creating a new builder, if necessary.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+

```swift
func seriesBuilder(for seriesType: HKSeriesType) -> HKSeriesBuilder?
```

## Mentioned in

- [Creating a workout route](../creating-a-workout-route.md)

## See Also

### Associating samples with the workout

- [`add(_:completion:)`](add(__completion_)~03431d.md) — Adds a sample to be associated with the workout.
- [`statistics(for:)`](statistics(for_)~e7f2b2.md) — Returns the statistics calculated for matching samples added to the workout.
