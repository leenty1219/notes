---
title: "NSLinguisticTagger.Options"
path: /documentation/foundation/nslinguistictagger/options
url: https://developer.apple.com/documentation/foundation/nslinguistictagger/options
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSLinguisticTagger.Options

*Structure*

Constants for linguistic tagger enumeration specifying which tokens to omit and whether to join names.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct Options
```

## Topics

### Constants

- [`omitWords`](options/omitwords.md) — Omit tokens of type [`word`](../nslinguistictag/word.md) (items considered to be words).
- [`omitPunctuation`](options/omitpunctuation.md) — Omit tokens of type [`punctuation`](../nslinguistictag/punctuation.md) (all punctuation).
- [`omitWhitespace`](options/omitwhitespace.md) — Omit tokens of type [`whitespace`](../nslinguistictag/whitespace.md) (whitespace of all sorts).
- [`omitOther`](options/omitother.md) — Omit tokens of type [`other`](../nslinguistictag/other.md) (non-linguistic items, such as symbols).
- [`joinNames`](options/joinnames.md) — Typically, multiple-word names will be returned as multiple tokens, following the standard tokenization practice of the tagger.  If this option is set, then multiple-word names will be joined together and returned as a single token.

### Initializers

- [`init(rawValue:)`](options/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Enumerating Linguistic Tags

- [Identifying Parts of Speech](../identifying-parts-of-speech.md) — Classify nouns, verbs, adjectives, and other parts of speech in a string.
- [Identifying People, Places, and Organizations](../identifying-people-places-and-organizations.md) — Use a linguistic tagger to perform named entity recognition on a string.
- [`enumerateTags(in:unit:scheme:options:using:)`](enumeratetags(in_unit_scheme_options_using_)~71942c.md) — Enumerates over a given range of the string for a particular unit and calls the specified block for each tag. *(deprecated)*
- [`enumerateTags(in:scheme:options:using:)`](enumeratetags(in_scheme_options_using_)~984de0.md) — Enumerates over a given range of the string and calls the specified block for each tag. *(deprecated)*
- [`enumerateTags(for:range:unit:scheme:options:orthography:using:)`](enumeratetags(for_range_unit_scheme_options_orthography_using_)~fa7ba2.md) — Enumerates over a given string and calls the specified block for each tag. *(deprecated)*
