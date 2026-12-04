---
title: "HKCategoryValueAppleWalkingSteadinessEvent"
path: /documentation/healthkit/hkcategoryvalueapplewalkingsteadinessevent
url: https://developer.apple.com/documentation/healthkit/hkcategoryvalueapplewalkingsteadinessevent
kind: enum
module: HealthKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS 1.0+, watchOS 8.0+"
---

# HKCategoryValueAppleWalkingSteadinessEvent

*Enumeration*

The value of an event triggered by a reduced score for the steadiness of the user’s gait.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum HKCategoryValueAppleWalkingSteadinessEvent
```

## Overview

These values indicate that the user received a Low or Very Low score for their Walking Steadiness. The [`HKCategoryValueAppleWalkingSteadinessEvent.repeatLow`](hkcategoryvalueapplewalkingsteadinessevent/repeatlow.md) and [`HKCategoryValueAppleWalkingSteadinessEvent.repeatVeryLow`](hkcategoryvalueapplewalkingsteadinessevent/repeatverylow.md) values indicate that the Low and Very Low scores persisted over a significant period of time.

## Topics

### Steadiness Values

- [`HKCategoryValueAppleWalkingSteadinessEvent.initialLow`](hkcategoryvalueapplewalkingsteadinessevent/initiallow.md) — The user received a below-normal steadiness score for their gait while walking.
- [`HKCategoryValueAppleWalkingSteadinessEvent.initialVeryLow`](hkcategoryvalueapplewalkingsteadinessevent/initialverylow.md) — The user received a steadiness score for their gait while walking that was considerably below normal.
- [`HKCategoryValueAppleWalkingSteadinessEvent.repeatLow`](hkcategoryvalueapplewalkingsteadinessevent/repeatlow.md) — The user’s below-normal score persists over a significant period of time.
- [`HKCategoryValueAppleWalkingSteadinessEvent.repeatVeryLow`](hkcategoryvalueapplewalkingsteadinessevent/repeatverylow.md) — The user’s considerably below-normal score persists over a significant period of time.

### Initializers

- [`init(rawValue:)`](hkcategoryvalueapplewalkingsteadinessevent/init(rawvalue_)~856649.md)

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
- [`HKCategoryValueSeverity`](hkcategoryvalueseverity.md) — Categories that represent the severity of a symptom.
- [`HKCategoryValueEnvironmentalAudioExposureEvent`](hkcategoryvalueenvironmentalaudioexposureevent.md) — Exposure events for environmental audio.
- [`HKCategoryValueHeadphoneAudioExposureEvent`](hkcategoryvalueheadphoneaudioexposureevent.md) — Exposure events for headphone audio.
- [`HKCategoryValueLowCardioFitnessEvent`](hkcategoryvaluelowcardiofitnessevent.md) — A value that indicates a low-level cardio fitness event.
- [`HKAppleWalkingSteadinessClassification`](hkapplewalkingsteadinessclassification.md) — A classification of a score based on the steadiness of the user’s gait.
- [`HKCategoryValuePregnancyTestResult`](hkcategoryvaluepregnancytestresult.md) — Category values that indicate the results of a home pregnancy test.
- [`HKCategoryValueProgesteroneTestResult`](hkcategoryvalueprogesteronetestresult.md) — A category value that indicates the result from a home progesterone test.
