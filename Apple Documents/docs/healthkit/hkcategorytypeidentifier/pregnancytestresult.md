---
title: "pregnancyTestResult"
path: /documentation/healthkit/hkcategorytypeidentifier/pregnancytestresult
url: https://developer.apple.com/documentation/healthkit/hkcategorytypeidentifier/pregnancytestresult
kind: property
module: HealthKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS 1.0+, watchOS 8.0+"
---

# pregnancyTestResult

*Type Property*

A category type that represents the results from a home pregnancy test.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS 1.0+, watchOS 8.0+

```swift
static let pregnancyTestResult: HKCategoryTypeIdentifier
```

## Discussion

Home pregnancy tests check for the presence of the human chorionic gonadotropin (hCG) hormone in a urine sample to determine if a person is pregnant.

Samples of this type use values from the [`HKCategoryValuePregnancyTestResult`](../hkcategoryvaluepregnancytestresult.md) enumeration.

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
- [`lactation`](lactation.md) — A category type that records lactation.
- [`HKCategoryValueVaginalBleeding`](../hkcategoryvaluevaginalbleeding.md) — A value that indicates the intensity of vaginal bleeding.
