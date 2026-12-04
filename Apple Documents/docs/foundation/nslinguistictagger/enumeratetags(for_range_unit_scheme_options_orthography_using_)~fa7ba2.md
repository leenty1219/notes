---
title: "enumerateTags(for:range:unit:scheme:options:orthography:using:)"
path: /documentation/foundation/nslinguistictagger/enumeratetags(for:range:unit:scheme:options:orthography:using:)
url: https://developer.apple.com/documentation/foundation/nslinguistictagger/enumeratetags(for:range:unit:scheme:options:orthography:using:)
kind: method
module: Foundation
platforms: "iOS 11.0+ (deprecated 27.2), iPadOS 11.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.13+ (deprecated 27.2), tvOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 4.0+ (deprecated 27.2)"
---

# enumerateTags(for:range:unit:scheme:options:orthography:using:)

*Type Method*

Enumerates over a given string and calls the specified block for each tag.

**Availability:** iOS 11.0+ (deprecated 27.2), iPadOS 11.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.13+ (deprecated 27.2), tvOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 4.0+ (deprecated 27.2)

```swift
class func enumerateTags(for string: String, range: NSRange, unit: NSLinguisticTaggerUnit, scheme: NSLinguisticTagScheme, options: NSLinguisticTagger.Options = [], orthography: NSOrthography?, using block: (NSLinguisticTag?, NSRange, UnsafeMutablePointer<ObjCBool>) -> Void)
```

## Parameters

- `string`: The string to enumerate over.
- `range`: The range to analyze.
- `unit`: The linguistic unit. For possible values, see [`NSLinguisticTaggerUnit`](../nslinguistictaggerunit.md)
- `scheme`: The tag scheme. For possible values, see [`NSLinguisticTagScheme`](../nslinguistictagscheme.md).
- `options`: The linguistic tagger options to use. See [`NSLinguisticTagger.Options`](options.md) for possible values.
- `orthography`: The orthography of the string. If unspecified, the orthography is automatically detected.
- `block`: The block to apply to ranges of the string.

  The block takes the following arguments:

  - **tag**: The located linguistic tag.
- **tokenRange**: The range of the linguistic tag.
- **stop**: A reference to a Boolean value. The block can set the value to [`true`](../../swift/true.md) to stop further processing of the set. The `stop` argument is an out-only argument. You should only ever set this Boolean to [`true`](../../swift/true.md) within the block.

## Discussion

This method’s block is called for all tokens intersecting a given range, supplying tags and ranges. The tagger segments the string into sentences and tokens as necessary, and return those ranges along with a tag for any scheme in its array of tag schemes. For example, if the tag scheme is [`lexicalClass`](../nslinguistictagscheme/lexicalclass.md), the tags specify the part of speech (for word tokens) or the type of whitespace or punctuation (for whitespace or punctuation tokens).  If the tag scheme is [`lemma`](../nslinguistictagscheme/lemma.md), the tags specify the stem form of the word (if known) for each word token.

> **Important**
>
>  This method enumerates over the ranges of all tokens that intersect the specified range.

This is a convenience method for initializing a linguistic tagger, setting the [`string`](string.md) property, and calling the [`enumerateTags(in:unit:scheme:options:using:)`](enumeratetags(in_unit_scheme_options_using_)~71942c.md) method. If you analyze the same string more than once, you should create a linguistic tagger object instead of calling this method.

## See Also

### Enumerating Linguistic Tags

- [Identifying Parts of Speech](../identifying-parts-of-speech.md) — Classify nouns, verbs, adjectives, and other parts of speech in a string.
- [Identifying People, Places, and Organizations](../identifying-people-places-and-organizations.md) — Use a linguistic tagger to perform named entity recognition on a string.
- [`enumerateTags(in:unit:scheme:options:using:)`](enumeratetags(in_unit_scheme_options_using_)~71942c.md) — Enumerates over a given range of the string for a particular unit and calls the specified block for each tag. *(deprecated)*
- [`enumerateTags(in:scheme:options:using:)`](enumeratetags(in_scheme_options_using_)~984de0.md) — Enumerates over a given range of the string and calls the specified block for each tag. *(deprecated)*
- [`NSLinguisticTagger.Options`](options.md) — Constants for linguistic tagger enumeration specifying which tokens to omit and whether to join names.
