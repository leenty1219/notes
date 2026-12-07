---
title: "HKElectrocardiogram.SymptomsStatus"
path: /documentation/healthkit/hkelectrocardiogram/symptomsstatus-swift.enum
url: https://developer.apple.com/documentation/healthkit/hkelectrocardiogram/symptomsstatus-swift.enum
kind: enum
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# HKElectrocardiogram.SymptomsStatus

*Enumeration*

Values indicating whether the user entered a symptom when they recorded the ECG.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
enum SymptomsStatus
```

## Topics

### Status

- [`HKElectrocardiogram.SymptomsStatus.none`](symptomsstatus-swift.enum/none.md) — The user didn’t experience any symptoms during the duration of the electrocardiogram reading.
- [`HKElectrocardiogram.SymptomsStatus.present`](symptomsstatus-swift.enum/present.md) — The user added a symptom when they recorded the ECG.
- [`HKElectrocardiogram.SymptomsStatus.notSet`](symptomsstatus-swift.enum/notset.md) — The user didn’t specify whether or not they experienced symptoms.

### Initializers

- [`init(rawValue:)`](symptomsstatus-swift.enum/init(rawvalue_)~856649.md)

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
- [`HKElectrocardiogram.Classification`](classification-swift.enum.md) — Classifications returned by Apple Watch’s ECG algorithm.
- [`averageHeartRate`](averageheartrate.md) — The user’s average heart rate during the ECG.
- [`symptomsStatus`](symptomsstatus-swift.property.md) — A value that indicates whether the user entered a symptom when they recorded the ECG.
