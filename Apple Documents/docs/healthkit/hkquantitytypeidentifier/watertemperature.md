---
title: "waterTemperature"
path: /documentation/healthkit/hkquantitytypeidentifier/watertemperature
url: https://developer.apple.com/documentation/healthkit/hkquantitytypeidentifier/watertemperature
kind: property
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# waterTemperature

*Type Property*

A quantity sample that records the water temperature.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
static let waterTemperature: HKQuantityTypeIdentifier
```

## Discussion

Apple Watch Ultra automatically records these samples during dive sessions and swimming workouts.

Water temperature samples use temperature units (see [`HKUnit`](../hkunit.md)) and measure discrete values (see [`HKQuantityAggregationStyle`](../hkquantityaggregationstyle.md)). Sample data may be condensed and/or coalesced by HealthKit. For more information, see [Accessing condensed workout samples](../accessing-condensed-workout-samples.md).

## See Also

### Diving

- [`underwaterDepth`](underwaterdepth.md) — A quantity sample that records a person’s depth underwater.
