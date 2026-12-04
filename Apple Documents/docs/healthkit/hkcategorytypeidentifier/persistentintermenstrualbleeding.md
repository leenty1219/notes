---
title: "persistentIntermenstrualBleeding"
path: /documentation/healthkit/hkcategorytypeidentifier/persistentintermenstrualbleeding
url: https://developer.apple.com/documentation/healthkit/hkcategorytypeidentifier/persistentintermenstrualbleeding
kind: property
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# persistentIntermenstrualBleeding

*Type Property*

A category sample that indicates persistent intermenstrual bleeding.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
static let persistentIntermenstrualBleeding: HKCategoryTypeIdentifier
```

## Discussion

HealthKit generates Cycle Deviation notifications based on the cycle data a person enters. HealthKit processes this data on their iOS device. If it detects a potential deviation, it sends a notification asking them to verify their logged cycle history. If the person confirms that their cycle history is accurate, HealthKit saves a corresponding sample of the detected Cycle Deviation to the HealthKit store.

Cycle Deviation notifications include:

- **Persistent spotting**: Persistent spotting, also known as irregular intermenstrual bleeding, is defined as spotting that occurs in at least two of your cycles in the last six months. HealthKit records verified instances using [`persistentIntermenstrualBleeding`](persistentintermenstrualbleeding.md) samples.
- **Prolonged periods**: Prolonged periods are defined as menstrual bleeding that lasts for ten or more days, and this has happened at least two times in the last six months. HealthKit records verified instances using [`prolongedMenstrualPeriods`](prolongedmenstrualperiods.md) samples.
- **Irregular cycles**: An irregular cycle is defined as at least a seventeen-day difference between a person’s shortest and longest cycles over the last six months. HealthKit records verified instances using [`irregularMenstrualCycles`](irregularmenstrualcycles.md) samples.
- **Infrequent periods**: An infrequent period is defined as having a period one or two times in the last six months. HealthKit records verified instances using [`infrequentMenstrualCycles`](infrequentmenstrualcycles.md) samples.

Use a [`HKCategoryValue.notApplicable`](../hkcategoryvalue/notapplicable.md) value with these samples.

> **Important**
>
>  These samples are read-only. You can request permission to read the samples using this identifier, but you can’t request authorization to share them. This means you can’t save new infrequent menstrual cycle samples to the HealthKit store.

## See Also

### Reproductive health

- [`menstrualFlow`](menstrualflow.md) — A category sample type that records menstrual cycles.
- [`intermenstrualBleeding`](intermenstrualbleeding.md) — A category sample type that records spotting outside the normal menstruation period.
- [`infrequentMenstrualCycles`](infrequentmenstrualcycles.md) — A category sample that indicates an infrequent menstrual cycle.
- [`irregularMenstrualCycles`](irregularmenstrualcycles.md) — A category sample that indicates an irregular menstrual cycle.
- [`prolongedMenstrualPeriods`](prolongedmenstrualperiods.md) — A category sample that indicates a prolonged menstrual cycle.
- [`basalBodyTemperature`](../hkquantitytypeidentifier/basalbodytemperature.md) — A quantity sample type that records the user’s basal body temperature.
- [`cervicalMucusQuality`](cervicalmucusquality.md) — A category sample type that records the quality of the user’s cervical mucus.
- [`ovulationTestResult`](ovulationtestresult.md) — A category sample type that records the result of an ovulation home test.
- [`progesteroneTestResult`](progesteronetestresult.md) — A category type that represents the results from a home progesterone test.
- [`sexualActivity`](sexualactivity.md) — A category sample type that records sexual activity.
- [`contraceptive`](contraceptive.md) — A category sample type that records the use of contraceptives.
- [`pregnancy`](pregnancy.md) — A category type that records pregnancy.
- [`pregnancyTestResult`](pregnancytestresult.md) — A category type that represents the results from a home pregnancy test.
- [`lactation`](lactation.md) — A category type that records lactation.
- [`HKCategoryValueVaginalBleeding`](../hkcategoryvaluevaginalbleeding.md) — A value that indicates the intensity of vaginal bleeding.
