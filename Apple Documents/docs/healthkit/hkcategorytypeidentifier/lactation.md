---
title: "lactation"
path: /documentation/healthkit/hkcategorytypeidentifier/lactation
url: https://developer.apple.com/documentation/healthkit/hkcategorytypeidentifier/lactation
kind: property
module: HealthKit
platforms: "iOS 14.3+, iPadOS 14.3+, Mac Catalyst 14.3+, macOS 13.0+, visionOS 1.0+, watchOS 7.2+"
---

# lactation

*Type Property*

A category type that records lactation.

**Availability:** iOS 14.3+, iPadOS 14.3+, Mac Catalyst 14.3+, macOS 13.0+, visionOS 1.0+, watchOS 7.2+

```swift
static let lactation: HKCategoryTypeIdentifier
```

## Discussion

Use a [`HKCategoryValue.notApplicable`](../hkcategoryvalue/notapplicable.md) value with samples of this type.

## See Also

### Reproductive health

- [`menstrualFlow`](menstrualflow.md) — A category sample type that records menstrual cycles.
- [`intermenstrualBleeding`](intermenstrualbleeding.md) — A category sample type that records spotting outside the normal menstruation period.
- [`infrequentMenstrualCycles`](infrequentmenstrualcycles.md) — A category sample that indicates an infrequent menstrual cycle.
- [`irregularMenstrualCycles`](irregularmenstrualcycles.md) — A category sample that indicates an irregular menstrual cycle.
- [`persistentIntermenstrualBleeding`](persistentintermenstrualbleeding.md) — A category sample that indicates persistent intermenstrual bleeding.
- [`prolongedMenstrualPeriods`](prolongedmenstrualperiods.md) — A category sample that indicates a prolonged menstrual cycle.
- [`basalBodyTemperature`](../hkquantitytypeidentifier/basalbodytemperature.md) — A quantity sample type that records the user’s basal body temperature.
- [`cervicalMucusQuality`](cervicalmucusquality.md) — A category sample type that records the quality of the user’s cervical mucus.
- [`ovulationTestResult`](ovulationtestresult.md) — A category sample type that records the result of an ovulation home test.
- [`progesteroneTestResult`](progesteronetestresult.md) — A category type that represents the results from a home progesterone test.
- [`sexualActivity`](sexualactivity.md) — A category sample type that records sexual activity.
- [`contraceptive`](contraceptive.md) — A category sample type that records the use of contraceptives.
- [`pregnancy`](pregnancy.md) — A category type that records pregnancy.
- [`pregnancyTestResult`](pregnancytestresult.md) — A category type that represents the results from a home pregnancy test.
- [`HKCategoryValueVaginalBleeding`](../hkcategoryvaluevaginalbleeding.md) — A value that indicates the intensity of vaginal bleeding.
