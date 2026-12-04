---
title: "HKCategoryTypeIdentifier"
path: /documentation/healthkit/hkcategorytypeidentifier
url: https://developer.apple.com/documentation/healthkit/hkcategorytypeidentifier
kind: struct
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# HKCategoryTypeIdentifier

*Structure*

Identifiers for creating category types.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
struct HKCategoryTypeIdentifier
```

## Overview

To create an [`HKCategoryType`](hkcategorytype.md) instance, pass an [`HKCategoryTypeIdentifier`](hkcategorytypeidentifier.md) value to the [`categoryType(forIdentifier:)`](hkobjecttype/categorytype(foridentifier_)~36a0e4.md) method.

For the complete list of quantity type identifiers, see Activity.

## Topics

### Activity

- [`appleStandHour`](hkcategorytypeidentifier/applestandhour.md) — A category sample type that counts the number of hours in the day during which the user has stood and moved for at least one minute per hour.
- [`lowCardioFitnessEvent`](hkcategorytypeidentifier/lowcardiofitnessevent.md) — An event that indicates the user’s VO2 max values consistently fall below a particular aerobic fitness threshold.

### Reproductive Health

- [`menstrualFlow`](hkcategorytypeidentifier/menstrualflow.md) — A category sample type that records menstrual cycles.
- [`intermenstrualBleeding`](hkcategorytypeidentifier/intermenstrualbleeding.md) — A category sample type that records spotting outside the normal menstruation period.
- [`infrequentMenstrualCycles`](hkcategorytypeidentifier/infrequentmenstrualcycles.md) — A category sample that indicates an infrequent menstrual cycle.
- [`irregularMenstrualCycles`](hkcategorytypeidentifier/irregularmenstrualcycles.md) — A category sample that indicates an irregular menstrual cycle.
- [`persistentIntermenstrualBleeding`](hkcategorytypeidentifier/persistentintermenstrualbleeding.md) — A category sample that indicates persistent intermenstrual bleeding.
- [`prolongedMenstrualPeriods`](hkcategorytypeidentifier/prolongedmenstrualperiods.md) — A category sample that indicates a prolonged menstrual cycle.
- [`cervicalMucusQuality`](hkcategorytypeidentifier/cervicalmucusquality.md) — A category sample type that records the quality of the user’s cervical mucus.
- [`ovulationTestResult`](hkcategorytypeidentifier/ovulationtestresult.md) — A category sample type that records the result of an ovulation home test.
- [`progesteroneTestResult`](hkcategorytypeidentifier/progesteronetestresult.md) — A category type that represents the results from a home progesterone test.
- [`sexualActivity`](hkcategorytypeidentifier/sexualactivity.md) — A category sample type that records sexual activity.
- [`contraceptive`](hkcategorytypeidentifier/contraceptive.md) — A category sample type that records the use of contraceptives.
- [`pregnancy`](hkcategorytypeidentifier/pregnancy.md) — A category type that records pregnancy.
- [`pregnancyTestResult`](hkcategorytypeidentifier/pregnancytestresult.md) — A category type that represents the results from a home pregnancy test.
- [`lactation`](hkcategorytypeidentifier/lactation.md) — A category type that records lactation.
- [`menopausalState`](hkcategorytypeidentifier/menopausalstate.md) — An identifier for samples that record a person’s menopausal state.
- [`bleedingAfterMenopause`](hkcategorytypeidentifier/bleedingaftermenopause.md) — An identifier for samples that record bleeding after menopause.

### Hearing

- [`environmentalAudioExposureEvent`](hkcategorytypeidentifier/environmentalaudioexposureevent.md) — A category sample type that records exposure to potentially damaging sounds from the environment.
- [`HKCategoryValueEnvironmentalAudioExposureEvent`](hkcategoryvalueenvironmentalaudioexposureevent.md) — Exposure events for environmental audio.
- [`headphoneAudioExposureEvent`](hkcategorytypeidentifier/headphoneaudioexposureevent.md) — A category sample type that records exposure to potentially damaging sounds from headphones.
- [`HKCategoryValueHeadphoneAudioExposureEvent`](hkcategoryvalueheadphoneaudioexposureevent.md) — Exposure events for headphone audio.
- [`audioExposureEvent`](hkcategorytypeidentifier/audioexposureevent.md) — A category sample type for audio exposure events. *(deprecated)*

### Vital Signs

- [`lowHeartRateEvent`](hkcategorytypeidentifier/lowheartrateevent.md) — A category sample type for low heart rate events.
- [`highHeartRateEvent`](hkcategorytypeidentifier/highheartrateevent.md) — A category sample type for high heart rate events.
- [`irregularHeartRhythmEvent`](hkcategorytypeidentifier/irregularheartrhythmevent.md) — A category sample type for irregular heart rhythm events.

### Mobility

- [`appleWalkingSteadinessEvent`](hkcategorytypeidentifier/applewalkingsteadinessevent.md) — A category sample type that records an incident where the user showed a reduced score for their gait’s steadiness.

### Symptoms

- [Symptom Type Identifiers](symptom-type-identifiers.md) — Identifiers for medical symptoms.

### Mindfulness and Sleep

- [`mindfulSession`](hkcategorytypeidentifier/mindfulsession.md) — A category sample type for recording a mindful session.
- [`sleepAnalysis`](hkcategorytypeidentifier/sleepanalysis.md) — A category sample type for sleep analysis information.

### Self Care

- [`toothbrushingEvent`](hkcategorytypeidentifier/toothbrushingevent.md) — A category sample type for toothbrushing events.
- [`handwashingEvent`](hkcategorytypeidentifier/handwashingevent.md) — A category sample type for handwashing events.

### Initializers

- [`init(rawValue:)`](hkcategorytypeidentifier/init(rawvalue_)~856649.md) — Returns a newly initialized category type identifier using the provided string.

### Type Properties - generated

- [`bleedingAfterMenopause`](hkcategorytypeidentifier/bleedingaftermenopause.md) — An identifier for samples that record bleeding after menopause.
- [`hypertensionEvent`](hkcategorytypeidentifier/hypertensionevent.md)
- [`menopausalState`](hkcategorytypeidentifier/menopausalstate.md) — An identifier for samples that record a person’s menopausal state.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Related Documentation

- [`categoryType(forIdentifier:)`](hkobjecttype/categorytype(foridentifier_)~36a0e4.md) — Returns the shared category type for the provided identifier.

### Creating category types

- [`categoryType(forIdentifier:)`](hkobjecttype/categorytype(foridentifier_)~36a0e4.md) — Returns the shared category type for the provided identifier.
