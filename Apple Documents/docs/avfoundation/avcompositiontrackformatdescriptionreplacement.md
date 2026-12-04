---
title: "AVCompositionTrackFormatDescriptionReplacement"
path: /documentation/avfoundation/avcompositiontrackformatdescriptionreplacement
url: https://developer.apple.com/documentation/avfoundation/avcompositiontrackformatdescriptionreplacement
kind: class
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# AVCompositionTrackFormatDescriptionReplacement

*Class*

An object that represents a format description and its replacement.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class AVCompositionTrackFormatDescriptionReplacement
```

## Topics

### Managing format descriptions

- [`originalFormatDescription`](avcompositiontrackformatdescriptionreplacement/originalformatdescription.md) — The format description to replace.
- [`replacementFormatDescription`](avcompositiontrackformatdescriptionreplacement/replacementformatdescription.md) — The replacement format description.

### Initializers

- [`init(coder:)`](avcompositiontrackformatdescriptionreplacement/init(coder_)~4dd5ba.md)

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

### Managing format descriptions

- [`formatDescriptions`](avcompositiontrack/formatdescriptions.md) — The format descriptions of the media samples that a track references.
- [`formatDescriptionReplacements`](avcompositiontrack/formatdescriptionreplacements.md) — The replacement format descriptions.
