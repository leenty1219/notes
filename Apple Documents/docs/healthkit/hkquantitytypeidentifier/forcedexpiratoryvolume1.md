---
title: "forcedExpiratoryVolume1"
path: /documentation/healthkit/hkquantitytypeidentifier/forcedexpiratoryvolume1
url: https://developer.apple.com/documentation/healthkit/hkquantitytypeidentifier/forcedexpiratoryvolume1
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# forcedExpiratoryVolume1

*Type Property*

A quantity sample type that measures the amount of air that can be forcibly exhaled from the lungs during the first second of a forced exhalation.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let forcedExpiratoryVolume1: HKQuantityTypeIdentifier
```

## Discussion

These samples use volume units (described in [`HKUnit`](../hkunit.md)) and measure discrete values (described in [`HKQuantityAggregationStyle`](../hkquantityaggregationstyle.md)).

## See Also

### Lab and test results

- [`bloodAlcoholContent`](bloodalcoholcontent.md) — A quantity sample type that measures the user’s blood alcohol content.
- [`bloodGlucose`](bloodglucose.md) — A quantity sample type that measures the user’s blood glucose level.
- [`electrodermalActivity`](electrodermalactivity.md) — A quantity sample type that measures electrodermal activity.
- [`forcedVitalCapacity`](forcedvitalcapacity.md) — A quantity sample type that measures the amount of air that can be forcibly exhaled from the lungs after taking the deepest breath possible.
- [`inhalerUsage`](inhalerusage.md) — A quantity sample type that measures the number of puffs the user takes from their inhaler.
- [`insulinDelivery`](insulindelivery.md) — A quantity sample that measures the amount of insulin delivered.
- [`numberOfTimesFallen`](numberoftimesfallen.md) — A quantity sample type that measures the number of times the user fell.
- [`peakExpiratoryFlowRate`](peakexpiratoryflowrate.md) — A quantity sample type that measures the user’s maximum flow rate generated during a forceful exhalation.
- [`peripheralPerfusionIndex`](peripheralperfusionindex.md) — A quantity sample type that measures the user’s peripheral perfusion index.
