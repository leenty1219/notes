---
title: "HKCategoryValueVaginalBleeding"
path: /documentation/healthkit/hkcategoryvaluevaginalbleeding
url: https://developer.apple.com/documentation/healthkit/hkcategoryvaluevaginalbleeding
kind: enum
module: HealthKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+"
---

# HKCategoryValueVaginalBleeding

*Enumeration*

A value that indicates the intensity of vaginal bleeding.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+

```swift
enum HKCategoryValueVaginalBleeding
```

## Overview

Use these values when creating [`HKCategorySample`](hkcategorysample.md) instances for bleeding-related category types, including [`bleedingDuringPregnancy`](hkcategorytypeidentifier/bleedingduringpregnancy.md), [`bleedingAfterMenopause`](hkcategorytypeidentifier/bleedingaftermenopause.md), and other vaginal bleeding types. Each value represents a different intensity level or confirmation of no bleeding.

## Topics

### Specifiying bleeding intensity values

- [`HKCategoryValueVaginalBleeding.unspecified`](hkcategoryvaluevaginalbleeding/unspecified.md) — A value that indicates an unspecified amount of vaginal bleeding.
- [`HKCategoryValueVaginalBleeding.light`](hkcategoryvaluevaginalbleeding/light.md) — A value that indicates light vaginal bleeding.
- [`HKCategoryValueVaginalBleeding.medium`](hkcategoryvaluevaginalbleeding/medium.md) — A value that indicates a medium amount of vaginal bleeding.
- [`HKCategoryValueVaginalBleeding.heavy`](hkcategoryvaluevaginalbleeding/heavy.md) — A value that indicates a heavy amount of vaginal bleeding.
- [`HKCategoryValueVaginalBleeding.none`](hkcategoryvaluevaginalbleeding/none.md) — A value that indicates no vaginal bleeding.

### Creating a value

- [`init(rawValue:)`](hkcategoryvaluevaginalbleeding/init(rawvalue_)~856649.md) — Initializes a vaginal bleeding value.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`HKCategoryValuePredicateProviding`](hkcategoryvaluepredicateproviding.md) — A protocol for objects that produce predicates that match category value samples.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Reproductive health

- [`menstrualFlow`](hkcategorytypeidentifier/menstrualflow.md) — A category sample type that records menstrual cycles.
- [`intermenstrualBleeding`](hkcategorytypeidentifier/intermenstrualbleeding.md) — A category sample type that records spotting outside the normal menstruation period.
- [`infrequentMenstrualCycles`](hkcategorytypeidentifier/infrequentmenstrualcycles.md) — A category sample that indicates an infrequent menstrual cycle.
- [`irregularMenstrualCycles`](hkcategorytypeidentifier/irregularmenstrualcycles.md) — A category sample that indicates an irregular menstrual cycle.
- [`persistentIntermenstrualBleeding`](hkcategorytypeidentifier/persistentintermenstrualbleeding.md) — A category sample that indicates persistent intermenstrual bleeding.
- [`prolongedMenstrualPeriods`](hkcategorytypeidentifier/prolongedmenstrualperiods.md) — A category sample that indicates a prolonged menstrual cycle.
- [`basalBodyTemperature`](hkquantitytypeidentifier/basalbodytemperature.md) — A quantity sample type that records the user’s basal body temperature.
- [`cervicalMucusQuality`](hkcategorytypeidentifier/cervicalmucusquality.md) — A category sample type that records the quality of the user’s cervical mucus.
- [`ovulationTestResult`](hkcategorytypeidentifier/ovulationtestresult.md) — A category sample type that records the result of an ovulation home test.
- [`progesteroneTestResult`](hkcategorytypeidentifier/progesteronetestresult.md) — A category type that represents the results from a home progesterone test.
- [`sexualActivity`](hkcategorytypeidentifier/sexualactivity.md) — A category sample type that records sexual activity.
- [`contraceptive`](hkcategorytypeidentifier/contraceptive.md) — A category sample type that records the use of contraceptives.
- [`pregnancy`](hkcategorytypeidentifier/pregnancy.md) — A category type that records pregnancy.
- [`pregnancyTestResult`](hkcategorytypeidentifier/pregnancytestresult.md) — A category type that represents the results from a home pregnancy test.
- [`lactation`](hkcategorytypeidentifier/lactation.md) — A category type that records lactation.
