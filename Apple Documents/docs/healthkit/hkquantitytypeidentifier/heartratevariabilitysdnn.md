---
title: "heartRateVariabilitySDNN"
path: /documentation/healthkit/hkquantitytypeidentifier/heartratevariabilitysdnn
url: https://developer.apple.com/documentation/healthkit/hkquantitytypeidentifier/heartratevariabilitysdnn
kind: property
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+"
---

# heartRateVariabilitySDNN

*Type Property*

A quantity sample type that measures the standard deviation of heartbeat intervals.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+

```swift
static let heartRateVariabilitySDNN: HKQuantityTypeIdentifier
```

## Discussion

These samples use time units (described in [`HKUnit`](../hkunit.md)) and measure discrete values (described in [`HKQuantityAggregationStyle`](../hkquantityaggregationstyle.md)).

HealthKit calculates the Heart rate variability (HRV) by measuring the variation between individual heartbeats. While there are multiple ways of computing HRV, HealthKit uses SDNN heart rate variability, which uses the standard deviation of the inter-beat (RR) intervals between normal heartbeats (typically measured in milliseconds). The system automatically records samples on Apple Watch.

## Topics

### Metadata

- [`HKMetadataKeyAlgorithmVersion`](../hkmetadatakeyalgorithmversion.md) — A key that indicates the version number of the algorithm used to calculate the sample’s value.

## See Also

### Vital signs

- [`heartRate`](heartrate.md) — A quantity sample type that measures the user’s heart rate.
- [`lowHeartRateEvent`](../hkcategorytypeidentifier/lowheartrateevent.md) — A category sample type for low heart rate events.
- [`highHeartRateEvent`](../hkcategorytypeidentifier/highheartrateevent.md) — A category sample type for high heart rate events.
- [`irregularHeartRhythmEvent`](../hkcategorytypeidentifier/irregularheartrhythmevent.md) — A category sample type for irregular heart rhythm events.
- [`restingHeartRate`](restingheartrate.md) — A quantity sample type that measures the user’s resting heart rate.
- [`heartRateRecoveryOneMinute`](heartraterecoveryoneminute.md) — A quantity sample that records the reduction in heart rate from the peak exercise rate to the rate one minute after exercising ended.
- [`atrialFibrillationBurden`](atrialfibrillationburden.md) — A quantity type that measures an estimate of the percentage of time a person’s heart shows signs of atrial fibrillation (AFib) while wearing Apple Watch.
- [`walkingHeartRateAverage`](walkingheartrateaverage.md) — A quantity sample type that measures the user’s heart rate while walking.
- [`HKDataTypeIdentifierHeartbeatSeries`](../hkdatatypeidentifierheartbeatseries.md) — A series sample containing heartbeat data.
- [`HKElectrocardiogramType`](../hkelectrocardiogramtype.md) — A type that identifies samples containing electrocardiogram data.
- [`oxygenSaturation`](oxygensaturation.md) — A quantity sample type that measures the user’s oxygen saturation.
- [`bodyTemperature`](bodytemperature.md) — A quantity sample type that measures the user’s body temperature.
- [`bloodPressure`](../hkcorrelationtypeidentifier/bloodpressure.md) — A correlation sample that combines a systolic sample and a diastolic sample into a single blood pressure reading.
- [`bloodPressureSystolic`](bloodpressuresystolic.md) — A quantity sample type that measures the user’s systolic blood pressure.
- [`bloodPressureDiastolic`](bloodpressurediastolic.md) — A quantity sample type that measures the user’s diastolic blood pressure.
