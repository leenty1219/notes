---
title: "heartRateRecoveryOneMinute"
path: /documentation/healthkit/hkquantitytypeidentifier/heartraterecoveryoneminute
url: https://developer.apple.com/documentation/healthkit/hkquantitytypeidentifier/heartraterecoveryoneminute
kind: property
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# heartRateRecoveryOneMinute

*Type Property*

A quantity sample that records the reduction in heart rate from the peak exercise rate to the rate one minute after exercising ended.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
static let heartRateRecoveryOneMinute: HKQuantityTypeIdentifier
```

## Discussion

Heart rate recovery samples use count units (described in [`HKUnit`](../hkunit.md)) and measure discrete values (described in [`HKQuantityAggregationStyle`](../hkquantityaggregationstyle.md)). These samples always record a positive value.

## See Also

### Vital signs

- [`heartRate`](heartrate.md) — A quantity sample type that measures the user’s heart rate.
- [`lowHeartRateEvent`](../hkcategorytypeidentifier/lowheartrateevent.md) — A category sample type for low heart rate events.
- [`highHeartRateEvent`](../hkcategorytypeidentifier/highheartrateevent.md) — A category sample type for high heart rate events.
- [`irregularHeartRhythmEvent`](../hkcategorytypeidentifier/irregularheartrhythmevent.md) — A category sample type for irregular heart rhythm events.
- [`restingHeartRate`](restingheartrate.md) — A quantity sample type that measures the user’s resting heart rate.
- [`heartRateVariabilitySDNN`](heartratevariabilitysdnn.md) — A quantity sample type that measures the standard deviation of heartbeat intervals.
- [`atrialFibrillationBurden`](atrialfibrillationburden.md) — A quantity type that measures an estimate of the percentage of time a person’s heart shows signs of atrial fibrillation (AFib) while wearing Apple Watch.
- [`walkingHeartRateAverage`](walkingheartrateaverage.md) — A quantity sample type that measures the user’s heart rate while walking.
- [`HKDataTypeIdentifierHeartbeatSeries`](../hkdatatypeidentifierheartbeatseries.md) — A series sample containing heartbeat data.
- [`HKElectrocardiogramType`](../hkelectrocardiogramtype.md) — A type that identifies samples containing electrocardiogram data.
- [`oxygenSaturation`](oxygensaturation.md) — A quantity sample type that measures the user’s oxygen saturation.
- [`bodyTemperature`](bodytemperature.md) — A quantity sample type that measures the user’s body temperature.
- [`bloodPressure`](../hkcorrelationtypeidentifier/bloodpressure.md) — A correlation sample that combines a systolic sample and a diastolic sample into a single blood pressure reading.
- [`bloodPressureSystolic`](bloodpressuresystolic.md) — A quantity sample type that measures the user’s systolic blood pressure.
- [`bloodPressureDiastolic`](bloodpressurediastolic.md) — A quantity sample type that measures the user’s diastolic blood pressure.
