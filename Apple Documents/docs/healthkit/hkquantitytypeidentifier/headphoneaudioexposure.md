---
title: "headphoneAudioExposure"
path: /documentation/healthkit/hkquantitytypeidentifier/headphoneaudioexposure
url: https://developer.apple.com/documentation/healthkit/hkquantitytypeidentifier/headphoneaudioexposure
kind: property
module: HealthKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# headphoneAudioExposure

*Type Property*

A quantity sample type that measures audio exposure from headphones.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static let headphoneAudioExposure: HKQuantityTypeIdentifier
```

## Discussion

These samples use sound pressure units (described in [`HKUnit`](../hkunit.md)). You create these units using the [`decibelAWeightedSoundPressureLevel()`](../hkunit/decibelaweightedsoundpressurelevel().md) method. They measure discrete values of the equivalent continuous sound pressure level, described in [`HKQuantityAggregationStyle.discreteEquivalentContinuousLevel`](../hkquantityaggregationstyle/discreteequivalentcontinuouslevel.md). Samples can be automatically detected by an iPhone or Apple Watch.

## See Also

### Hearing

- [`environmentalAudioExposure`](environmentalaudioexposure.md) — A quantity sample type that measures audio exposure to sounds in the environment.
- [`environmentalAudioExposureEvent`](../hkcategorytypeidentifier/environmentalaudioexposureevent.md) — A category sample type that records exposure to potentially damaging sounds from the environment.
- [`headphoneAudioExposureEvent`](../hkcategorytypeidentifier/headphoneaudioexposureevent.md) — A category sample type that records exposure to potentially damaging sounds from headphones.
- [`audioExposureEvent`](../hkcategorytypeidentifier/audioexposureevent.md) — A category sample type for audio exposure events. *(deprecated)*
