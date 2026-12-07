---
title: "Morphology.GrammaticalGender"
path: /documentation/foundation/morphology/grammaticalgender-swift.enum
url: https://developer.apple.com/documentation/foundation/morphology/grammaticalgender-swift.enum
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# Morphology.GrammaticalGender

*Enumeration*

A representation of grammatical gender, used for inflecting strings.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum GrammaticalGender
```

## Topics

### Determining Grammatical Gender

- [`Morphology.GrammaticalGender.feminine`](grammaticalgender-swift.enum/feminine.md) — The feminine grammatical gender.
- [`Morphology.GrammaticalGender.masculine`](grammaticalgender-swift.enum/masculine.md) — The masculine grammatical gender.
- [`Morphology.GrammaticalGender.neuter`](grammaticalgender-swift.enum/neuter.md) — A value to not specify gender when inflecting a string.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing Grammatical Properties

- [`isUnspecified`](isunspecified.md) — A Boolean value that indicates whether this instance specifies no particular grammar.
- [`grammaticalGender`](grammaticalgender-swift.property.md) — The grammatical gender used for inflecting strings with this morphology.
- [`number`](number.md) — The grammatical number used for inflecting strings with this morphology.
- [`Morphology.GrammaticalNumber`](grammaticalnumber.md) — A representation of grammatical number, used for inflecting strings.
- [`partOfSpeech`](partofspeech-swift.property.md) — The grammatical part of speech used for inflecting strings with this morphology.
- [`Morphology.PartOfSpeech`](partofspeech-swift.enum.md) — A representation of grammatical parts of speech, used for inflecting strings.
