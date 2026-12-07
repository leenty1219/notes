---
title: "HKStateOfMind"
path: /documentation/healthkit/hkstateofmind
url: https://developer.apple.com/documentation/healthkit/hkstateofmind
kind: class
module: HealthKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+"
---

# HKStateOfMind

*Class*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+

```swift
class HKStateOfMind
```

## Topics

### Initializers

- [`init(date:kind:valence:labels:associations:metadata:)`](hkstateofmind/init(date_kind_valence_labels_associations_metadata_)~4473f1.md)

### Instance Properties

- [`associations`](hkstateofmind/associations-7gwps.md)
- [`kind`](hkstateofmind/kind-swift.property.md)
- [`labels`](hkstateofmind/labels-994n4.md)
- [`valence`](hkstateofmind/valence.md)
- [`valenceClassification`](hkstateofmind/valenceclassification-swift.property.md)

## Relationships

### Inherits From

- [`HKSample`](hksample.md) — A HealthKit sample represents a piece of data associated with a start and end time.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Classes

- [`HKAudiogramSensitivityPointClampingRange`](hkaudiogramsensitivitypointclampingrange.md) — Defines the range within which an ear’s sensitivity point may have been clamped, if any.
- [`HKAudiogramSensitivityTest`](hkaudiogramsensitivitytest.md)
- [`HKBiologicalSexObject`](hkbiologicalsexobject.md) — This class acts as a wrapper for the [`HKBiologicalSex`](hkbiologicalsex.md) enumeration.
- [`HKBloodTypeObject`](hkbloodtypeobject.md) — This class acts as a wrapper for the [`HKBloodType`](hkbloodtype.md) enumeration.
- [`HKFitzpatrickSkinTypeObject`](hkfitzpatrickskintypeobject.md) — This class acts as a wrapper for the [`HKFitzpatrickSkinType`](hkfitzpatrickskintype.md) enumeration.
- [`HKGAD7Assessment`](hkgad7assessment.md)
- [`HKPHQ9Assessment`](hkphq9assessment.md)
- [`HKScoredAssessment`](hkscoredassessment.md)
- [`HKScoredAssessmentType`](hkscoredassessmenttype.md)
- [`HKStateOfMindType`](hkstateofmindtype.md)
- [`HKWheelchairUseObject`](hkwheelchairuseobject.md) — This class acts as a wrapper for the wheelchair use enumeration.
