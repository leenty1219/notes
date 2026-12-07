---
title: "insulinDelivery"
path: /documentation/healthkit/hkquantitytypeidentifier/insulindelivery
url: https://developer.apple.com/documentation/healthkit/hkquantitytypeidentifier/insulindelivery
kind: property
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+"
---

# insulinDelivery

*Type Property*

A quantity sample that measures the amount of insulin delivered.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+

```swift
static let insulinDelivery: HKQuantityTypeIdentifier
```

## Discussion

These samples use international units (IU) (described in [`HKUnit`](../hkunit.md)) and measure cumulative values (described in [`HKQuantityAggregationStyle`](../hkquantityaggregationstyle.md)).

## Topics

### Metadata Keys

- [`HKMetadataKeyInsulinDeliveryReason`](../hkmetadatakeyinsulindeliveryreason.md) — The medical reason for administering insulin.

## See Also

### Related Documentation

- [`HKQuantityTypeIdentifier`](../hkquantitytypeidentifier.md) — The identifiers that create quantity type objects.
- [`HKQuantitySample`](../hkquantitysample.md) — A sample that represents a quantity, including the value and the units.
- [`HKQuantity`](../hkquantity.md) — An object that stores a value for a given unit.

### Lab and test results

- [`bloodAlcoholContent`](bloodalcoholcontent.md) — A quantity sample type that measures the user’s blood alcohol content.
- [`bloodGlucose`](bloodglucose.md) — A quantity sample type that measures the user’s blood glucose level.
- [`electrodermalActivity`](electrodermalactivity.md) — A quantity sample type that measures electrodermal activity.
- [`forcedExpiratoryVolume1`](forcedexpiratoryvolume1.md) — A quantity sample type that measures the amount of air that can be forcibly exhaled from the lungs during the first second of a forced exhalation.
- [`forcedVitalCapacity`](forcedvitalcapacity.md) — A quantity sample type that measures the amount of air that can be forcibly exhaled from the lungs after taking the deepest breath possible.
- [`inhalerUsage`](inhalerusage.md) — A quantity sample type that measures the number of puffs the user takes from their inhaler.
- [`numberOfTimesFallen`](numberoftimesfallen.md) — A quantity sample type that measures the number of times the user fell.
- [`peakExpiratoryFlowRate`](peakexpiratoryflowrate.md) — A quantity sample type that measures the user’s maximum flow rate generated during a forceful exhalation.
- [`peripheralPerfusionIndex`](peripheralperfusionindex.md) — A quantity sample type that measures the user’s peripheral perfusion index.
