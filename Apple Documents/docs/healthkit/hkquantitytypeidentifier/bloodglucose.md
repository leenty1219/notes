---
title: "bloodGlucose"
path: /documentation/healthkit/hkquantitytypeidentifier/bloodglucose
url: https://developer.apple.com/documentation/healthkit/hkquantitytypeidentifier/bloodglucose
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# bloodGlucose

*Type Property*

A quantity sample type that measures the user’s blood glucose level.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let bloodGlucose: HKQuantityTypeIdentifier
```

## Discussion

These samples use mass/volume units (described in [`HKUnit`](../hkunit.md)) and measure discrete values (described in [`HKQuantityAggregationStyle`](../hkquantityaggregationstyle.md)).

Please pay attention to the following issues while creating blood glucose samples:

- Blood glucose samples may be measured in mg/dL (milligrams per deciliter) or mmol/L (millimoles per liter), depending on the region.
- The Health app lets users select their preferred units. The Health app uses these units for both the display and manual entry of blood glucose samples.
- You can access the preferred units using the [`preferredUnits(for:completion:)`](../hkhealthstore/preferredunits(for_completion_)~4a18ba.md) method. If your app connects to a glucose meter that uses units other than the preferred units, alert the user. You can also recommend that users change their preferred units to match the glucose meter.
- Don’t save samples to HealthKit when the blood glucose meter is processing control solution.

## Topics

### Metadata Keys

- [`HKMetadataKeyBloodGlucoseMealTime`](../hkmetadatakeybloodglucosemealtime.md) — A key that indicates the relative timing of a blood glucose reading to a meal.

## See Also

### Related Documentation

- [`HKQuantityTypeIdentifier`](../hkquantitytypeidentifier.md) — The identifiers that create quantity type objects.
- [`HKQuantitySample`](../hkquantitysample.md) — A sample that represents a quantity, including the value and the units.
- [`HKQuantity`](../hkquantity.md) — An object that stores a value for a given unit.

### Lab and test results

- [`bloodAlcoholContent`](bloodalcoholcontent.md) — A quantity sample type that measures the user’s blood alcohol content.
- [`electrodermalActivity`](electrodermalactivity.md) — A quantity sample type that measures electrodermal activity.
- [`forcedExpiratoryVolume1`](forcedexpiratoryvolume1.md) — A quantity sample type that measures the amount of air that can be forcibly exhaled from the lungs during the first second of a forced exhalation.
- [`forcedVitalCapacity`](forcedvitalcapacity.md) — A quantity sample type that measures the amount of air that can be forcibly exhaled from the lungs after taking the deepest breath possible.
- [`inhalerUsage`](inhalerusage.md) — A quantity sample type that measures the number of puffs the user takes from their inhaler.
- [`insulinDelivery`](insulindelivery.md) — A quantity sample that measures the amount of insulin delivered.
- [`numberOfTimesFallen`](numberoftimesfallen.md) — A quantity sample type that measures the number of times the user fell.
- [`peakExpiratoryFlowRate`](peakexpiratoryflowrate.md) — A quantity sample type that measures the user’s maximum flow rate generated during a forceful exhalation.
- [`peripheralPerfusionIndex`](peripheralperfusionindex.md) — A quantity sample type that measures the user’s peripheral perfusion index.
