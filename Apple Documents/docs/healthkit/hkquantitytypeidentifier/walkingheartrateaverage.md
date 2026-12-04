---
title: "walkingHeartRateAverage"
path: /documentation/healthkit/hkquantitytypeidentifier/walkingheartrateaverage
url: https://developer.apple.com/documentation/healthkit/hkquantitytypeidentifier/walkingheartrateaverage
kind: property
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+"
---

# walkingHeartRateAverage

*Type Property*

A quantity sample type that measures the user’s heart rate while walking.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+

```swift
static let walkingHeartRateAverage: HKQuantityTypeIdentifier
```

## Discussion

These samples use count/time units (described in [`HKUnit`](../hkunit.md)) and measure discrete values (described in [`HKQuantityAggregationStyle`](../hkquantityaggregationstyle.md)).

A user’s average heart rate while walking is correlated to their fitness level, because it corresponds to their heart’s efficiency while physically active. Apple Watch estimates the walking heart rate by averaging heart rate samples taken while the user is walking, as well as heart rate samples taken during walking workout sessions.

Because walking heart rate estimates become more accurate as the day progresses, the system may delete earlier samples and replace them with better estimates. Apple Watch replaces only the samples written by the watch for the current or previous day.

> **Note**
>
>  Walking heart rate samples are automatically created by HealthKit. You cannot save your own walking heart rate samples; however, you can query these samples.

## See Also

### Vital signs

- [`heartRate`](heartrate.md) — A quantity sample type that measures the user’s heart rate.
- [`lowHeartRateEvent`](../hkcategorytypeidentifier/lowheartrateevent.md) — A category sample type for low heart rate events.
- [`highHeartRateEvent`](../hkcategorytypeidentifier/highheartrateevent.md) — A category sample type for high heart rate events.
- [`irregularHeartRhythmEvent`](../hkcategorytypeidentifier/irregularheartrhythmevent.md) — A category sample type for irregular heart rhythm events.
- [`restingHeartRate`](restingheartrate.md) — A quantity sample type that measures the user’s resting heart rate.
- [`heartRateVariabilitySDNN`](heartratevariabilitysdnn.md) — A quantity sample type that measures the standard deviation of heartbeat intervals.
- [`heartRateRecoveryOneMinute`](heartraterecoveryoneminute.md) — A quantity sample that records the reduction in heart rate from the peak exercise rate to the rate one minute after exercising ended.
- [`atrialFibrillationBurden`](atrialfibrillationburden.md) — A quantity type that measures an estimate of the percentage of time a person’s heart shows signs of atrial fibrillation (AFib) while wearing Apple Watch.
- [`HKDataTypeIdentifierHeartbeatSeries`](../hkdatatypeidentifierheartbeatseries.md) — A series sample containing heartbeat data.
- [`HKElectrocardiogramType`](../hkelectrocardiogramtype.md) — A type that identifies samples containing electrocardiogram data.
- [`oxygenSaturation`](oxygensaturation.md) — A quantity sample type that measures the user’s oxygen saturation.
- [`bodyTemperature`](bodytemperature.md) — A quantity sample type that measures the user’s body temperature.
- [`bloodPressure`](../hkcorrelationtypeidentifier/bloodpressure.md) — A correlation sample that combines a systolic sample and a diastolic sample into a single blood pressure reading.
- [`bloodPressureSystolic`](bloodpressuresystolic.md) — A quantity sample type that measures the user’s systolic blood pressure.
- [`bloodPressureDiastolic`](bloodpressurediastolic.md) — A quantity sample type that measures the user’s diastolic blood pressure.
