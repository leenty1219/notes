---
title: "NSLinguisticTaggerUnit"
path: /documentation/foundation/nslinguistictaggerunit
url: https://developer.apple.com/documentation/foundation/nslinguistictaggerunit
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSLinguisticTaggerUnit

*Enumeration*

Constants representing linguistic units.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum NSLinguisticTaggerUnit
```

## Overview

You use these constants with the [`availableTagSchemes(for:language:)`](nslinguistictagger/availabletagschemes(for_language_)~5d96f5.md) method as well as the [`tag(for:at:unit:scheme:orthography:tokenRange:)`](nslinguistictagger/tag(for_at_unit_scheme_orthography_tokenrange_)~774b49.md),  [`tags(in:unit:scheme:options:tokenRanges:)`](nslinguistictagger/tags(in_unit_scheme_options_tokenranges_)~811534.md), and [`enumerateTags(in:unit:scheme:options:using:)`](nslinguistictagger/enumeratetags(in_unit_scheme_options_using_)~71942c.md) methods.

## Topics

### Constants

- [`NSLinguisticTaggerUnit.document`](nslinguistictaggerunit/document.md) — The document in its entirety.
- [`NSLinguisticTaggerUnit.paragraph`](nslinguistictaggerunit/paragraph.md) — An individual paragraph.
- [`NSLinguisticTaggerUnit.sentence`](nslinguistictaggerunit/sentence.md) — An individual sentence.
- [`NSLinguisticTaggerUnit.word`](nslinguistictaggerunit/word.md) — An individual word.

### Initializers

- [`init(rawValue:)`](nslinguistictaggerunit/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Supporting Types

- [`NSLinguisticTagScheme`](nslinguistictagscheme.md) — Constants for the tag schemes specified when initializing a linguistic tagger.
- [`NSLinguisticTag`](nslinguistictag.md) — A token, lexical class, name, lemma, language, or script returned by a linguistic tagger for natural language text.
