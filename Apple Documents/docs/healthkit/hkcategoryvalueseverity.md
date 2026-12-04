---
title: "HKCategoryValueSeverity"
path: /documentation/healthkit/hkcategoryvalueseverity
url: https://developer.apple.com/documentation/healthkit/hkcategoryvalueseverity
kind: enum
module: HealthKit
platforms: "iOS 13.6+, iPadOS 13.6+, Mac Catalyst 13.6+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# HKCategoryValueSeverity

*Enumeration*

Categories that represent the severity of a symptom.

**Availability:** iOS 13.6+, iPadOS 13.6+, Mac Catalyst 13.6+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
enum HKCategoryValueSeverity
```

## Topics

### Severity Categories

- [`HKCategoryValueSeverity.notPresent`](hkcategoryvalueseverity/notpresent.md) — The symptom is not present.
- [`HKCategoryValueSeverity.mild`](hkcategoryvalueseverity/mild.md) — The symptom is mild.
- [`HKCategoryValueSeverity.moderate`](hkcategoryvalueseverity/moderate.md) — The symptom is moderate.
- [`HKCategoryValueSeverity.severe`](hkcategoryvalueseverity/severe.md) — The symptom is severe.
- [`HKCategoryValueSeverity.unspecified`](hkcategoryvalueseverity/unspecified.md) — The symptom’s severity is not specified.

### Initializers

- [`init(rawValue:)`](hkcategoryvalueseverity/init(rawvalue_)~856649.md)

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

### Assigning Values

- [`HKCategoryValue`](hkcategoryvalue.md) — Categories that are undefined.
- [`HKCategoryValueCervicalMucusQuality`](hkcategoryvaluecervicalmucusquality.md) — Categories that represent the user’s cervical mucus quality.
- [`HKCategoryValueMenstrualFlow`](hkcategoryvaluemenstrualflow.md) — Categories that indicate the amount of menstrual flow for a given sample. *(deprecated)*
- [`HKCategoryValueOvulationTestResult`](hkcategoryvalueovulationtestresult.md) — Categories that represent the result of an ovulation home test.
- [`HKCategoryValueContraceptive`](hkcategoryvaluecontraceptive.md) — The type of contraceptive.
- [`HKCategoryValueSleepAnalysis`](hkcategoryvaluesleepanalysis.md) — Categories that represent the result of a sleep analysis.
- [`HKCategoryValueAppetiteChanges`](hkcategoryvalueappetitechanges.md) — Categories that represent change in appetite.
- [`HKCategoryValuePresence`](hkcategoryvaluepresence.md) — Categories that indicate whether a symptom is present.
- [`HKCategoryValueEnvironmentalAudioExposureEvent`](hkcategoryvalueenvironmentalaudioexposureevent.md) — Exposure events for environmental audio.
- [`HKCategoryValueHeadphoneAudioExposureEvent`](hkcategoryvalueheadphoneaudioexposureevent.md) — Exposure events for headphone audio.
- [`HKCategoryValueLowCardioFitnessEvent`](hkcategoryvaluelowcardiofitnessevent.md) — A value that indicates a low-level cardio fitness event.
- [`HKAppleWalkingSteadinessClassification`](hkapplewalkingsteadinessclassification.md) — A classification of a score based on the steadiness of the user’s gait.
- [`HKCategoryValueAppleWalkingSteadinessEvent`](hkcategoryvalueapplewalkingsteadinessevent.md) — The value of an event triggered by a reduced score for the steadiness of the user’s gait.
- [`HKCategoryValuePregnancyTestResult`](hkcategoryvaluepregnancytestresult.md) — Category values that indicate the results of a home pregnancy test.
- [`HKCategoryValueProgesteroneTestResult`](hkcategoryvalueprogesteronetestresult.md) — A category value that indicates the result from a home progesterone test.
