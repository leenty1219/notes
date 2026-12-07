---
title: "NSLinguisticTagger"
path: /documentation/foundation/nslinguistictagger
url: https://developer.apple.com/documentation/foundation/nslinguistictagger
kind: class
module: Foundation
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# NSLinguisticTagger

*Class*

Analyze natural language text to tag part of speech and lexical class, identify names, perform lemmatization, and determine the language and script.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
class NSLinguisticTagger
```

## Mentioned in

- [Tokenizing Natural Language Text](tokenizing-natural-language-text.md)
- [Identifying Parts of Speech](identifying-parts-of-speech.md)
- [Identifying People, Places, and Organizations](identifying-people-places-and-organizations.md)

## Overview

[`NSLinguisticTagger`](nslinguistictagger.md) provides a uniform interface to a variety of natural language processing functionality with support for many different languages and scripts. You can use this class to segment natural language text into paragraphs, sentences, or words, and tag information about those segments, such as part of speech, lexical class, lemma, script, and language.

When you create a linguistic tagger, you specify what kind of information you’re interested in by passing one or more [`NSLinguisticTagScheme`](nslinguistictagscheme.md) values. Set the [`string`](nslinguistictagger/string.md) property to the natural language text you want to analyze, and the linguistic tagger processes it according to the specified tag schemes. You can then enumerate over the tags in a specified range, using the methods described in Enumerating Linguistic Tags, to get the information requested for a given scheme and unit.

### Thread Safety

A single instance of [`NSLinguisticTagger`](nslinguistictagger.md) should not be used simultaneously from multiple threads.

## Topics

### First Steps

- [Tokenizing Natural Language Text](tokenizing-natural-language-text.md) — Enumerate the words in a string.
- [`init(tagSchemes:options:)`](nslinguistictagger/init(tagschemes_options_)~8a09d0.md) — Creates a linguistic tagger instance using the specified tag schemes and options. *(deprecated)*
- [`string`](nslinguistictagger/string.md) — The string being analyzed by the linguistic tagger. *(deprecated)*

### Getting the Tag Schemes

- [`availableTagSchemes(for:language:)`](nslinguistictagger/availabletagschemes(for_language_)~5d96f5.md) — Returns the tag schemes available for a particular unit and language on the current device. *(deprecated)*
- [`availableTagSchemes(forLanguage:)`](nslinguistictagger/availabletagschemes(forlanguage_)~214daf.md) — Returns the tag schemes available for a particular language on the current device. *(deprecated)*
- [`tagSchemes`](nslinguistictagger/tagschemes.md) — Returns the tag schemes configured for this linguistic tagger. For possible values, see [`NSLinguisticTagScheme`](nslinguistictagscheme.md). *(deprecated)*

### Determining the Dominant Language and Orthography

- [`dominantLanguage(for:)`](nslinguistictagger/dominantlanguage(for_)~6f0628.md) — Returns the dominant language for the specified string. *(deprecated)*
- [`dominantLanguage`](nslinguistictagger/dominantlanguage.md) — Returns the dominant language of the string set for the linguistic tagger. *(deprecated)*
- [`orthography(at:effectiveRange:)`](nslinguistictagger/orthography(at_effectiverange_)~83e733.md) — Returns the orthography at the index and also returns the effective range. *(deprecated)*
- [`setOrthography(_:range:)`](nslinguistictagger/setorthography(__range_)~169345.md) — Sets the orthography for the specified range. *(deprecated)*

### Enumerating Linguistic Tags

- [Identifying Parts of Speech](identifying-parts-of-speech.md) — Classify nouns, verbs, adjectives, and other parts of speech in a string.
- [Identifying People, Places, and Organizations](identifying-people-places-and-organizations.md) — Use a linguistic tagger to perform named entity recognition on a string.
- [`enumerateTags(in:unit:scheme:options:using:)`](nslinguistictagger/enumeratetags(in_unit_scheme_options_using_)~71942c.md) — Enumerates over a given range of the string for a particular unit and calls the specified block for each tag. *(deprecated)*
- [`enumerateTags(in:scheme:options:using:)`](nslinguistictagger/enumeratetags(in_scheme_options_using_)~984de0.md) — Enumerates over a given range of the string and calls the specified block for each tag. *(deprecated)*
- [`enumerateTags(for:range:unit:scheme:options:orthography:using:)`](nslinguistictagger/enumeratetags(for_range_unit_scheme_options_orthography_using_)~fa7ba2.md) — Enumerates over a given string and calls the specified block for each tag. *(deprecated)*
- [`NSLinguisticTagger.Options`](nslinguistictagger/options.md) — Constants for linguistic tagger enumeration specifying which tokens to omit and whether to join names.

### Getting Linguistic Tags

- [`tag(at:unit:scheme:tokenRange:)`](nslinguistictagger/tag(at_unit_scheme_tokenrange_)~f86318.md) — Returns a tag for a single scheme, for a given linguistic unit, at the specified character position. *(deprecated)*
- [`tag(at:scheme:tokenRange:sentenceRange:)`](nslinguistictagger/tag(at_scheme_tokenrange_sentencerange_)~ba0896.md) — Returns a tag for a single scheme at the specified character position. *(deprecated)*
- [`tag(for:at:unit:scheme:orthography:tokenRange:)`](nslinguistictagger/tag(for_at_unit_scheme_orthography_tokenrange_)~774b49.md) — Returns a tag for a single scheme, for a given linguistic unit, at the specified character position in a string. *(deprecated)*
- [`tags(in:unit:scheme:options:tokenRanges:)`](nslinguistictagger/tags(in_unit_scheme_options_tokenranges_)~811534.md) — Returns an array of linguistic tags and token ranges for a given string range and linguistic unit. *(deprecated)*
- [`tags(in:scheme:options:tokenRanges:)`](nslinguistictagger/tags(in_scheme_options_tokenranges_)~4834e1.md) — Returns an array of linguistic tags and token ranges for a given string range. *(deprecated)*
- [`tags(for:range:unit:scheme:options:orthography:tokenRanges:)`](nslinguistictagger/tags(for_range_unit_scheme_options_orthography_tokenranges_)~17b324.md) — Returns an array of linguistic tags and token ranges for a given string and linguistic unit. *(deprecated)*

### Determining the Range of a Unit Token

- [`tokenRange(at:unit:)`](nslinguistictagger/tokenrange(at_unit_)~350bee.md) — Returns the range of the linguistic unit containing the specified character index. *(deprecated)*
- [`sentenceRange(for:)`](nslinguistictagger/sentencerange(for_)~7c5eb8.md) — Returns the range of a sentence containing the specified range. *(deprecated)*

### Determining the Possible Tags

- [`possibleTags(at:scheme:tokenRange:sentenceRange:scores:)`](nslinguistictagger/possibletags(at_scheme_tokenrange_sentencerange_scores_)~195f49.md) — Returns an array of possible tags for the given scheme at the specified range, supplying matching scores. *(deprecated)*

### Notifying for Changes to the Analyzed String

- [`stringEdited(in:changeInLength:)`](nslinguistictagger/stringedited(in_changeinlength_)~25d1cc.md) — Notifies the linguistic tagger that the string (if mutable) has changed as specified by the parameters. *(deprecated)*

### Supporting Types

- [`NSLinguisticTagScheme`](nslinguistictagscheme.md) — Constants for the tag schemes specified when initializing a linguistic tagger.
- [`NSLinguisticTaggerUnit`](nslinguistictaggerunit.md) — Constants representing linguistic units.
- [`NSLinguisticTag`](nslinguistictag.md) — A token, lexical class, name, lemma, language, or script returned by a linguistic tagger for natural language text.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Deprecated

- [Deprecated String Encodings](1497268-deprecated-string-encodings.md)
