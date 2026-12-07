---
title: "HKCategoryValueAudioExposureEvent"
path: /documentation/healthkit/hkcategoryvalueaudioexposureevent
url: https://developer.apple.com/documentation/healthkit/hkcategoryvalueaudioexposureevent
kind: enum
module: HealthKit
platforms: "iOS 13.0+ (deprecated 14.0), iPadOS 13.0+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0), macOS, visionOS 1.0+ (deprecated 1.0), watchOS 6.0+ (deprecated 7.0)"
---

# HKCategoryValueAudioExposureEvent

*Enumeration*

Categories that indicate audio exposure events.

**Availability:** iOS 13.0+ (deprecated 14.0), iPadOS 13.0+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0), macOS, visionOS 1.0+ (deprecated 1.0), watchOS 6.0+ (deprecated 7.0)

```swift
enum HKCategoryValueAudioExposureEvent
```

## Topics

### Exposure Events

- [`HKCategoryValueAudioExposureEvent.loudEnvironment`](hkcategoryvalueaudioexposureevent/loudenvironment.md) — Exposure to a loud environment. *(deprecated)*

### Initializers

- [`init(rawValue:)`](hkcategoryvalueaudioexposureevent/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Assigning Values

- [`HKCategoryValue`](hkcategoryvalue.md) — Categories that are undefined.
- [`HKCategoryValueCervicalMucusQuality`](hkcategoryvaluecervicalmucusquality.md) — Categories that represent the user’s cervical mucus quality.
- [`HKCategoryValueMenstrualFlow`](hkcategoryvaluemenstrualflow.md) — Categories that indicate the amount of menstrual flow for a given sample. *(deprecated)*
- [`HKCategoryValueOvulationTestResult`](hkcategoryvalueovulationtestresult.md) — Categories that represent the result of an ovulation home test.
- [`HKCategoryValueContraceptive`](hkcategoryvaluecontraceptive.md) — The type of contraceptive.
- [`HKCategoryValueSleepAnalysis`](hkcategoryvaluesleepanalysis.md) — Categories that represent the result of a sleep analysis.
- [`HKCategoryValueAppetiteChanges`](hkcategoryvalueappetitechanges.md) — Categories that represent change in appetite.
- [`HKCategoryValuePresence`](hkcategoryvaluepresence.md) — Categories that indicate whether a symptom is present.
- [`HKCategoryValueSeverity`](hkcategoryvalueseverity.md) — Categories that represent the severity of a symptom.
- [`HKCategoryValueEnvironmentalAudioExposureEvent`](hkcategoryvalueenvironmentalaudioexposureevent.md) — Exposure events for environmental audio.
- [`HKCategoryValueHeadphoneAudioExposureEvent`](hkcategoryvalueheadphoneaudioexposureevent.md) — Exposure events for headphone audio.
- [`HKCategoryValueLowCardioFitnessEvent`](hkcategoryvaluelowcardiofitnessevent.md) — A value that indicates a low-level cardio fitness event.
- [`HKAppleWalkingSteadinessClassification`](hkapplewalkingsteadinessclassification.md) — A classification of a score based on the steadiness of the user’s gait.
- [`HKCategoryValueAppleWalkingSteadinessEvent`](hkcategoryvalueapplewalkingsteadinessevent.md) — The value of an event triggered by a reduced score for the steadiness of the user’s gait.
- [`HKCategoryValuePregnancyTestResult`](hkcategoryvaluepregnancytestresult.md) — Category values that indicate the results of a home pregnancy test.
