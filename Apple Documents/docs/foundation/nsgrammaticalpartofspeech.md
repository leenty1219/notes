---
title: "NSGrammaticalPartOfSpeech"
path: /documentation/foundation/nsgrammaticalpartofspeech
url: https://developer.apple.com/documentation/foundation/nsgrammaticalpartofspeech
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# NSGrammaticalPartOfSpeech

*Enumeration*

A representation of grammatical parts of speech, used for inflecting strings.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum NSGrammaticalPartOfSpeech
```

## Topics

### Determining Part of Speech

- [`NSGrammaticalPartOfSpeech.determiner`](nsgrammaticalpartofspeech/determiner.md) — A determiner, as used as a part of speech.
- [`NSGrammaticalPartOfSpeech.pronoun`](nsgrammaticalpartofspeech/pronoun.md) — A pronoun, as used as a part of speech.
- [`NSGrammaticalPartOfSpeech.letter`](nsgrammaticalpartofspeech/letter.md) — A letter, as used as a part of speech.
- [`NSGrammaticalPartOfSpeech.adverb`](nsgrammaticalpartofspeech/adverb.md) — An adverb, as used as a part of speech.
- [`NSGrammaticalPartOfSpeech.particle`](nsgrammaticalpartofspeech/particle.md) — A particle, as used as a part of speech.
- [`NSGrammaticalPartOfSpeech.adjective`](nsgrammaticalpartofspeech/adjective.md) — An adjective, as used as a part of speech.
- [`NSGrammaticalPartOfSpeech.adposition`](nsgrammaticalpartofspeech/adposition.md) — An adposition, as used as a part of speech.
- [`NSGrammaticalPartOfSpeech.verb`](nsgrammaticalpartofspeech/verb.md) — A verb, as used as a part of speech.
- [`NSGrammaticalPartOfSpeech.noun`](nsgrammaticalpartofspeech/noun.md) — A noun, as used as a part of speech.
- [`NSGrammaticalPartOfSpeech.conjunction`](nsgrammaticalpartofspeech/conjunction.md) — A conjunction, as used as a part of speech.
- [`NSGrammaticalPartOfSpeech.numeral`](nsgrammaticalpartofspeech/numeral.md) — A numeral, as used as a part of speech.
- [`NSGrammaticalPartOfSpeech.interjection`](nsgrammaticalpartofspeech/interjection.md) — An interjection, as used as a part of speech.
- [`NSGrammaticalPartOfSpeech.preposition`](nsgrammaticalpartofspeech/preposition.md) — A preposition, as used as a part of speech.
- [`NSGrammaticalPartOfSpeech.abbreviation`](nsgrammaticalpartofspeech/abbreviation.md) — An abbreviation, as used as a part of speech.
- [`NSGrammaticalPartOfSpeech.notSet`](nsgrammaticalpartofspeech/notset.md) — A value that indicates the part of speech is unset.

### Initializers

- [`init(rawValue:)`](nsgrammaticalpartofspeech/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing Grammatical Properties

- [`NSGrammaticalGender`](nsgrammaticalgender.md) — A representation of grammatical gender, used for inflecting strings.
- [`NSGrammaticalNumber`](nsgrammaticalnumber.md) — A representation of grammatical number, used for inflecting strings.
