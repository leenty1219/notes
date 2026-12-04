---
title: "NSLinguisticTag"
path: /documentation/foundation/nslinguistictag
url: https://developer.apple.com/documentation/foundation/nslinguistictag
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSLinguisticTag

*Structure*

A token, lexical class, name, lemma, language, or script returned by a linguistic tagger for natural language text.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct NSLinguisticTag
```

## Overview

When you create a linguistic tagger, you specify one or more [`NSLinguisticTagScheme`](nslinguistictagscheme.md) constants that correspond to the kind of information you want to know about a selection of natural language text.  When working with linguistic tags using the methods described in Getting Linguistic Tags and Enumerating Linguistic Tags, the returned value depends on the specified scheme. The [`NSLinguisticTag`](nslinguistictag.md) type represents the constant values that can be returned for certain [`NSLinguisticTagScheme`](nslinguistictagscheme.md) values.

## Topics

### Token Types

- [`word`](nslinguistictag/word.md) — The token indicates a word. *(deprecated)*
- [`punctuation`](nslinguistictag/punctuation.md) — The token indicates punctuation. *(deprecated)*
- [`whitespace`](nslinguistictag/whitespace.md) — The token indicates white space of any sort. *(deprecated)*
- [`other`](nslinguistictag/other.md) — The token indicates a non-linguistic item, such as a symbol. *(deprecated)*

### Lexical Classes

- [`noun`](nslinguistictag/noun.md) — The token is a noun. *(deprecated)*
- [`verb`](nslinguistictag/verb.md) — This token is a verb. *(deprecated)*
- [`adjective`](nslinguistictag/adjective.md) — This token is an adjective *(deprecated)*
- [`adverb`](nslinguistictag/adverb.md) — This token is an adverb. *(deprecated)*
- [`pronoun`](nslinguistictag/pronoun.md) — This token is a pronoun. *(deprecated)*
- [`determiner`](nslinguistictag/determiner.md) — This token is a determiner. *(deprecated)*
- [`particle`](nslinguistictag/particle.md) — This token is a particle. *(deprecated)*
- [`preposition`](nslinguistictag/preposition.md) — This token is a preposition. *(deprecated)*
- [`number`](nslinguistictag/number.md) — This token is a number. *(deprecated)*
- [`conjunction`](nslinguistictag/conjunction.md) — This token is a conjunction. *(deprecated)*
- [`interjection`](nslinguistictag/interjection.md) — This token is an interjection. *(deprecated)*
- [`classifier`](nslinguistictag/classifier.md) — This token is a classifier. *(deprecated)*
- [`idiom`](nslinguistictag/idiom.md) — This token is an idiom. *(deprecated)*
- [`otherWord`](nslinguistictag/otherword.md) — This token is a word other than a kind described by other lexical classes (noun, verb, adjective, adverb, pronoun, determiner, particle, preposition, number, conjunction, interjection, classifier, and idiom). *(deprecated)*
- [`sentenceTerminator`](nslinguistictag/sentenceterminator.md) — This token is a sentence terminator. *(deprecated)*
- [`openQuote`](nslinguistictag/openquote.md) — This token is an open quote. *(deprecated)*
- [`closeQuote`](nslinguistictag/closequote.md) — This token is a close quote. *(deprecated)*
- [`openParenthesis`](nslinguistictag/openparenthesis.md) — This token is an open parenthesis. *(deprecated)*
- [`closeParenthesis`](nslinguistictag/closeparenthesis.md) — This token is a close parenthesis. *(deprecated)*
- [`wordJoiner`](nslinguistictag/wordjoiner.md) — This token is a word joiner. *(deprecated)*
- [`dash`](nslinguistictag/dash.md) — This token is a dash. *(deprecated)*
- [`otherPunctuation`](nslinguistictag/otherpunctuation.md) — This token is punctuation other than a kind described by other lexical classes (sentence terminator, open or close quote, open or close parenthesis, word joiner, and dash). *(deprecated)*
- [`paragraphBreak`](nslinguistictag/paragraphbreak.md) — This token is a paragraph break. *(deprecated)*
- [`otherWhitespace`](nslinguistictag/otherwhitespace.md) — This token is whitespace other than a kind described by other lexical classes (paragraph break). *(deprecated)*

### Name Types

- [`personalName`](nslinguistictag/personalname.md) — This token is a personal name. *(deprecated)*
- [`organizationName`](nslinguistictag/organizationname.md) — This token is an organization name. *(deprecated)*
- [`placeName`](nslinguistictag/placename.md) — This token is a place name. *(deprecated)*

### Initializers

- [`init(_:)`](nslinguistictag/init(__)~00a2b9.md)
- [`init(rawValue:)`](nslinguistictag/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Supporting Types

- [`NSLinguisticTagScheme`](nslinguistictagscheme.md) — Constants for the tag schemes specified when initializing a linguistic tagger.
- [`NSLinguisticTaggerUnit`](nslinguistictaggerunit.md) — Constants representing linguistic units.
