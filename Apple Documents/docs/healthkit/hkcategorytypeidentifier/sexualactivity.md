---
title: "sexualActivity"
path: /documentation/healthkit/hkcategorytypeidentifier/sexualactivity
url: https://developer.apple.com/documentation/healthkit/hkcategorytypeidentifier/sexualactivity
kind: property
module: HealthKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# sexualActivity

*Type Property*

A category sample type that records sexual activity.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let sexualActivity: HKCategoryTypeIdentifier
```

## Discussion

Use a [`HKCategoryValue.notApplicable`](../hkcategoryvalue/notapplicable.md) value with these samples. These samples can include [`HKMetadataKeySexualActivityProtectionUsed`](../hkmetadatakeysexualactivityprotectionused.md) metadata.

## Topics

### Metadata Keys

- [`HKMetadataKeySexualActivityProtectionUsed`](../hkmetadatakeysexualactivityprotectionused.md) — A key that indicates whether protection was used during sexual activity. This metadata key can be used with [`sexualActivity`](sexualactivity.md) category samples.

## See Also

### Related Documentation

- [`HKCategoryValue`](../hkcategoryvalue.md) — Categories that are undefined.
- [`HKCategoryTypeIdentifier`](../hkcategorytypeidentifier.md) — Identifiers for creating category types.
- [`HKCategoryType`](../hkcategorytype.md) — A type that identifies samples that contain a value from a small set of possible values.
- [`HKCategorySample`](../hkcategorysample.md) — A sample with values from a short list of possible values.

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
- [`contraceptive`](contraceptive.md) — A category sample type that records the use of contraceptives.
- [`pregnancy`](pregnancy.md) — A category type that records pregnancy.
- [`pregnancyTestResult`](pregnancytestresult.md) — A category type that represents the results from a home pregnancy test.
- [`lactation`](lactation.md) — A category type that records lactation.
- [`HKCategoryValueVaginalBleeding`](../hkcategoryvaluevaginalbleeding.md) — A value that indicates the intensity of vaginal bleeding.
