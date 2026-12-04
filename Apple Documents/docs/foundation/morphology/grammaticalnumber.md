---
title: "Morphology.GrammaticalNumber"
path: /documentation/foundation/morphology/grammaticalnumber
url: https://developer.apple.com/documentation/foundation/morphology/grammaticalnumber
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# Morphology.GrammaticalNumber

*Enumeration*

A representation of grammatical number, used for inflecting strings.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum GrammaticalNumber
```

## Topics

### Determining Grammatical Number

- [`Morphology.GrammaticalNumber.zero`](grammaticalnumber/zero.md) — Zero persons or things, as used for a gramnatical number.
- [`Morphology.GrammaticalNumber.singular`](grammaticalnumber/singular.md) — A single person or thing, as used for a grammatical number.
- [`Morphology.GrammaticalNumber.plural`](grammaticalnumber/plural.md) — Multiple persons or things, as used for a grammatical number.
- [`Morphology.GrammaticalNumber.pluralTwo`](grammaticalnumber/pluraltwo.md) — Two persons or things, as used for a grammatical number.
- [`Morphology.GrammaticalNumber.pluralFew`](grammaticalnumber/pluralfew.md) — A small number of persons or things, as used for a grammatical number.
- [`Morphology.GrammaticalNumber.pluralMany`](grammaticalnumber/pluralmany.md) — A large number of persons or things, as used for a grammatical number.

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
- [`Morphology.GrammaticalGender`](grammaticalgender-swift.enum.md) — A representation of grammatical gender, used for inflecting strings.
- [`number`](number.md) — The grammatical number used for inflecting strings with this morphology.
- [`partOfSpeech`](partofspeech-swift.property.md) — The grammatical part of speech used for inflecting strings with this morphology.
- [`Morphology.PartOfSpeech`](partofspeech-swift.enum.md) — A representation of grammatical parts of speech, used for inflecting strings.
