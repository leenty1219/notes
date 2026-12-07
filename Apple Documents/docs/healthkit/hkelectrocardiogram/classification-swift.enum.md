---
title: "HKElectrocardiogram.Classification"
path: /documentation/healthkit/hkelectrocardiogram/classification-swift.enum
url: https://developer.apple.com/documentation/healthkit/hkelectrocardiogram/classification-swift.enum
kind: enum
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# HKElectrocardiogram.Classification

*Enumeration*

Classifications returned by Apple Watch’s ECG algorithm.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
enum Classification
```

## Topics

### Classifications

- [`HKElectrocardiogram.Classification.sinusRhythm`](classification-swift.enum/sinusrhythm.md) — The sample exhibits no signs of atrial fibrillation.
- [`HKElectrocardiogram.Classification.atrialFibrillation`](classification-swift.enum/atrialfibrillation.md) — The sample exhibits signs of atrial fibrillation.
- [`HKElectrocardiogram.Classification.inconclusiveHighHeartRate`](classification-swift.enum/inconclusivehighheartrate.md) — An unclassifiable sample caused by a rapid heart rate.
- [`HKElectrocardiogram.Classification.inconclusiveLowHeartRate`](classification-swift.enum/inconclusivelowheartrate.md) — An unclassifiable sample caused by a heart rate below 50 bpm.
- [`HKElectrocardiogram.Classification.inconclusivePoorReading`](classification-swift.enum/inconclusivepoorreading.md) — An unclassifiable sample caused by an unclear signal.
- [`HKElectrocardiogram.Classification.inconclusiveOther`](classification-swift.enum/inconclusiveother.md) — An unclassifiable sample caused by an unknown issue.
- [`HKElectrocardiogram.Classification.unrecognized`](classification-swift.enum/unrecognized.md) — A sample classification that this version of HealthKit doesn’t recognize.
- [`HKElectrocardiogram.Classification.notSet`](classification-swift.enum/notset.md) — A sample that doesn’t have an assigned classification.

### Initializers

- [`init(rawValue:)`](classification-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing Overview Information

- [`classification`](classification-swift.property.md) — The ECG’s classification.
- [`averageHeartRate`](averageheartrate.md) — The user’s average heart rate during the ECG.
- [`symptomsStatus`](symptomsstatus-swift.property.md) — A value that indicates whether the user entered a symptom when they recorded the ECG.
- [`HKElectrocardiogram.SymptomsStatus`](symptomsstatus-swift.enum.md) — Values indicating whether the user entered a symptom when they recorded the ECG.
