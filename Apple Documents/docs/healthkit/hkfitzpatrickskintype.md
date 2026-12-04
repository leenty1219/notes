---
title: "HKFitzpatrickSkinType"
path: /documentation/healthkit/hkfitzpatrickskintype
url: https://developer.apple.com/documentation/healthkit/hkfitzpatrickskintype
kind: enum
module: HealthKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKFitzpatrickSkinType

*Enumeration*

Categories representing the user’s skin type based on the Fitzpatrick scale.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum HKFitzpatrickSkinType
```

## Overview

The Fitzpatrick scale is a numerical classification for skin color based on the skins response to sun exposure in terms of the degree of burning and tanning.

## Topics

### Constants

- [`HKFitzpatrickSkinType.notSet`](hkfitzpatrickskintype/notset.md) — Either the user’s skin type is not set, or the user has not granted your app permission to read the skin type.
- [`HKFitzpatrickSkinType.I`](hkfitzpatrickskintype/i.md) — Pale white skin that always burns easily in the sun and never tans.
- [`HKFitzpatrickSkinType.II`](hkfitzpatrickskintype/ii.md) — White skin that burns easily and tans minimally.
- [`HKFitzpatrickSkinType.III`](hkfitzpatrickskintype/iii.md) — White to light brown skin that burns moderately and tans uniformly.
- [`HKFitzpatrickSkinType.IV`](hkfitzpatrickskintype/iv.md) — Beige-olive, lightly tanned skin that burns minimally and tans moderately.
- [`HKFitzpatrickSkinType.V`](hkfitzpatrickskintype/v.md) — Brown skin that rarely burns and tans profusely.
- [`HKFitzpatrickSkinType.VI`](hkfitzpatrickskintype/vi.md) — Dark brown to black skin that never burns and tans profusely.

### Initializers

- [`init(rawValue:)`](hkfitzpatrickskintype/init(rawvalue_)~856649.md)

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
- [`HKWheelchairUse`](hkwheelchairuse.md) — Constants indicating the user’s wheelchair use.
