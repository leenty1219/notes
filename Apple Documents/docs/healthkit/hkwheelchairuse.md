---
title: "HKWheelchairUse"
path: /documentation/healthkit/hkwheelchairuse
url: https://developer.apple.com/documentation/healthkit/hkwheelchairuse
kind: enum
module: HealthKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+"
---

# HKWheelchairUse

*Enumeration*

Constants indicating the user’s wheelchair use.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+

```swift
enum HKWheelchairUse
```

## Topics

### Constants

- [`HKWheelchairUse.notSet`](hkwheelchairuse/notset.md) — Either the wheelchair use is not set or the user has not granted your app permission to read that information.
- [`HKWheelchairUse.no`](hkwheelchairuse/no.md) — The user does not use a wheelchair.
- [`HKWheelchairUse.yes`](hkwheelchairuse/yes.md) — The user uses a wheelchair.

### Initializers

- [`init(rawValue:)`](hkwheelchairuse/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Enumerations

- [`HKAudiogramConductionType`](hkaudiogramconductiontype.md)
- [`HKAudiogramSensitivityTestSide`](hkaudiogramsensitivitytestside.md)
- [`HKCategoryValueVaginalBleeding`](hkcategoryvaluevaginalbleeding.md) — A value that indicates the intensity of vaginal bleeding.
- [`HKGAD7Assessment.Answer`](hkgad7assessment/answer.md)
- [`HKGAD7Assessment.Risk`](hkgad7assessment/risk-swift.enum.md)
- [`HKPHQ9Assessment.Answer`](hkphq9assessment/answer.md)
- [`HKPHQ9Assessment.Risk`](hkphq9assessment/risk-swift.enum.md)
- [`HKStateOfMind.Association`](hkstateofmind/association.md)
- [`HKStateOfMind.Kind`](hkstateofmind/kind-swift.enum.md)
- [`HKStateOfMind.Label`](hkstateofmind/label.md)
- [`HKStateOfMind.ValenceClassification`](hkstateofmind/valenceclassification-swift.enum.md)
- [`HKWorkoutEffortRelationshipQueryOptions`](hkworkouteffortrelationshipqueryoptions.md)
- [`HKBiologicalSex`](hkbiologicalsex.md) — Constants indicating the user’s sex.
- [`HKBloodType`](hkbloodtype.md) — Constants indicating the user’s blood type.
- [`HKFitzpatrickSkinType`](hkfitzpatrickskintype.md) — Categories representing the user’s skin type based on the Fitzpatrick scale.
