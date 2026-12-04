---
title: "HKAudiogramSensitivityPoint"
path: /documentation/healthkit/hkaudiogramsensitivitypoint
url: https://developer.apple.com/documentation/healthkit/hkaudiogramsensitivitypoint
kind: class
module: HealthKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# HKAudiogramSensitivityPoint

*Class*

A hearing sensitivity reading associated with a hearing test.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class HKAudiogramSensitivityPoint
```

## Topics

### Creating Sensitivity Points

- [`init(frequency:leftEarSensitivity:rightEarSensitivity:)`](hkaudiogramsensitivitypoint/init(frequency_leftearsensitivity_rightearsensitivity_)~f123c1.md) — Creates a new sensitivity point. *(deprecated)*

### Accessing Data

- [`frequency`](hkaudiogramsensitivitypoint/frequency.md) — The frequency tested in the hearing test.
- [`leftEarSensitivity`](hkaudiogramsensitivitypoint/leftearsensitivity.md) — The sensitivity of the left ear. *(deprecated)*
- [`rightEarSensitivity`](hkaudiogramsensitivitypoint/rightearsensitivity.md) — The sensitivity of the right ear. *(deprecated)*

### Initializers

- [`init(coder:)`](hkaudiogramsensitivitypoint/init(coder_)~4dd5ba.md)
- [`init(frequency:tests:)`](hkaudiogramsensitivitypoint/init(frequency_tests_)~8c85b3.md)

### Instance Properties

- [`tests`](hkaudiogramsensitivitypoint/tests.md)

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
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Audiograms

- [`HKAudiogramSample`](hkaudiogramsample.md) — A sample that stores an audiogram.
