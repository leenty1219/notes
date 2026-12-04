---
title: "Morphology.PartOfSpeech"
path: /documentation/foundation/morphology/partofspeech-swift.enum
url: https://developer.apple.com/documentation/foundation/morphology/partofspeech-swift.enum
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# Morphology.PartOfSpeech

*Enumeration*

A representation of grammatical parts of speech, used for inflecting strings.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum PartOfSpeech
```

## Topics

### Determining Part of Speech

- [`Morphology.PartOfSpeech.determiner`](partofspeech-swift.enum/determiner.md) — A determiner, as used as a part of speech.
- [`Morphology.PartOfSpeech.pronoun`](partofspeech-swift.enum/pronoun.md) — A pronoun, as used as a part of speech.
- [`Morphology.PartOfSpeech.letter`](partofspeech-swift.enum/letter.md) — A letter, as used as a part of speech.
- [`Morphology.PartOfSpeech.adverb`](partofspeech-swift.enum/adverb.md) — An adverb, as used as a part of speech.
- [`Morphology.PartOfSpeech.particle`](partofspeech-swift.enum/particle.md) — A particle, as used as a part of speech.
- [`Morphology.PartOfSpeech.adjective`](partofspeech-swift.enum/adjective.md) — An adjective, as used as a part of speech.
- [`Morphology.PartOfSpeech.adposition`](partofspeech-swift.enum/adposition.md) — An adposition, as used as a part of speech.
- [`Morphology.PartOfSpeech.verb`](partofspeech-swift.enum/verb.md) — A verb, as used as a part of speech.
- [`Morphology.PartOfSpeech.noun`](partofspeech-swift.enum/noun.md) — A noun, as used as a part of speech.
- [`Morphology.PartOfSpeech.conjunction`](partofspeech-swift.enum/conjunction.md) — A conjunction, as used as a part of speech.
- [`Morphology.PartOfSpeech.numeral`](partofspeech-swift.enum/numeral.md) — A numeral, as used as a part of speech.
- [`Morphology.PartOfSpeech.interjection`](partofspeech-swift.enum/interjection.md) — An interjection, as used as a part of speech.
- [`Morphology.PartOfSpeech.preposition`](partofspeech-swift.enum/preposition.md) — A preposition, as used as a part of speech.
- [`Morphology.PartOfSpeech.abbreviation`](partofspeech-swift.enum/abbreviation.md) — An abbreviation, as used as a part of speech.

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
- [`Morphology.GrammaticalNumber`](grammaticalnumber.md) — A representation of grammatical number, used for inflecting strings.
- [`partOfSpeech`](partofspeech-swift.property.md) — The grammatical part of speech used for inflecting strings with this morphology.
