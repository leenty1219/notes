---
title: "HKBloodType"
path: /documentation/healthkit/hkbloodtype
url: https://developer.apple.com/documentation/healthkit/hkbloodtype
kind: enum
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKBloodType

*Enumeration*

Constants indicating the user’s blood type.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum HKBloodType
```

## Topics

### Constants

- [`HKBloodType.notSet`](hkbloodtype/notset.md) — Either the user’s blood type is not set, or the user has not granted your app permission to read the blood type.
- [`HKBloodType.aPositive`](hkbloodtype/apositive.md) — The user has an A+ blood type.
- [`HKBloodType.aNegative`](hkbloodtype/anegative.md) — The user has an A– blood type.
- [`HKBloodType.bPositive`](hkbloodtype/bpositive.md) — The user has an B+ blood type.
- [`HKBloodType.bNegative`](hkbloodtype/bnegative.md) — The user has an B– blood type.
- [`HKBloodType.abPositive`](hkbloodtype/abpositive.md) — The user has an AB+ blood type.
- [`HKBloodType.abNegative`](hkbloodtype/abnegative.md) — The user has an AB– blood type.
- [`HKBloodType.oPositive`](hkbloodtype/opositive.md) — The user has an O+ blood type.
- [`HKBloodType.oNegative`](hkbloodtype/onegative.md) — The user has an O– blood type.

### Initializers

- [`init(rawValue:)`](hkbloodtype/init(rawvalue_)~856649.md)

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
- [`HKFitzpatrickSkinType`](hkfitzpatrickskintype.md) — Categories representing the user’s skin type based on the Fitzpatrick scale.
- [`HKWheelchairUse`](hkwheelchairuse.md) — Constants indicating the user’s wheelchair use.
