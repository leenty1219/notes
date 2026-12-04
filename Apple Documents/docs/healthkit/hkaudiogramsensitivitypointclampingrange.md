---
title: "HKAudiogramSensitivityPointClampingRange"
path: /documentation/healthkit/hkaudiogramsensitivitypointclampingrange
url: https://developer.apple.com/documentation/healthkit/hkaudiogramsensitivitypointclampingrange
kind: class
module: HealthKit
platforms: "iOS 18.1+, iPadOS 18.1+, Mac Catalyst 18.1+, macOS 15.1+, visionOS 2.1+, watchOS 11.1+"
---

# HKAudiogramSensitivityPointClampingRange

*Class*

Defines the range within which an ear’s sensitivity point may have been clamped, if any.

**Availability:** iOS 18.1+, iPadOS 18.1+, Mac Catalyst 18.1+, macOS 15.1+, visionOS 2.1+, watchOS 11.1+

```swift
class HKAudiogramSensitivityPointClampingRange
```

## Overview

At times, it may be required to indicate that a sensitivity point has been clamped to a range. These reasons include but are not limited to user safety, hardware limitations, or algorithm features.

## Topics

### Initializers

- [`init(coder:)`](hkaudiogramsensitivitypointclampingrange/init(coder_)~4dd5ba.md)
- [`init(lowerBound:upperBound:)`](hkaudiogramsensitivitypointclampingrange/init(lowerbound_upperbound_)~0d1f19.md)

### Instance Properties

- [`lowerBound`](hkaudiogramsensitivitypointclampingrange/lowerbound.md)
- [`upperBound`](hkaudiogramsensitivitypointclampingrange/upperbound.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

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

- [`HKAudiogramSensitivityTest`](hkaudiogramsensitivitytest.md)
- [`HKBiologicalSexObject`](hkbiologicalsexobject.md) — This class acts as a wrapper for the [`HKBiologicalSex`](hkbiologicalsex.md) enumeration.
- [`HKBloodTypeObject`](hkbloodtypeobject.md) — This class acts as a wrapper for the [`HKBloodType`](hkbloodtype.md) enumeration.
- [`HKFitzpatrickSkinTypeObject`](hkfitzpatrickskintypeobject.md) — This class acts as a wrapper for the [`HKFitzpatrickSkinType`](hkfitzpatrickskintype.md) enumeration.
- [`HKGAD7Assessment`](hkgad7assessment.md)
- [`HKPHQ9Assessment`](hkphq9assessment.md)
- [`HKScoredAssessment`](hkscoredassessment.md)
- [`HKScoredAssessmentType`](hkscoredassessmenttype.md)
- [`HKStateOfMind`](hkstateofmind.md)
- [`HKStateOfMindType`](hkstateofmindtype.md)
- [`HKWheelchairUseObject`](hkwheelchairuseobject.md) — This class acts as a wrapper for the wheelchair use enumeration.
