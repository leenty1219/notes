---
title: "language"
path: /documentation/foundation/nslinguistictagscheme/language
url: https://developer.apple.com/documentation/foundation/nslinguistictagscheme/language
kind: property
module: Foundation
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# language

*Type Property*

Supplies the language for a token, if one can be determined.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
static let language: NSLinguisticTagScheme
```

## Discussion

Each value for this tag scheme is a BCP-47 language identifier. For example, the language identifier for English is “en” and the identifier for Chinese written using the Simplified Chinese script is “zh-Hans”. The identifier “und” is used if a specific language cannot be determined.

The tagger generally attempts to determine the language of text at the level of an entire sentence, paragraph, or document, rather than word by word.

## See Also

### Schemes

- [`tokenType`](tokentype.md) — Classifies tokens according to their broad type:  word, punctuation, or whitespace. *(deprecated)*
- [`lexicalClass`](lexicalclass.md) — Classifies tokens according to class:  part of speech, type of punctuation, or whitespace. *(deprecated)*
- [`nameType`](nametype.md) — Classifies tokens according to whether they are part of a named entity. *(deprecated)*
- [`nameTypeOrLexicalClass`](nametypeorlexicalclass.md) — Classifies tokens corresponding to names according to [`nameType`](nametype.md), and classifies all other tokens according to [`lexicalClass`](lexicalclass.md). *(deprecated)*
- [`lemma`](lemma.md) — Supplies a stem form of a word token, if known. *(deprecated)*
- [`script`](script.md) — Supplies the script for a token, if one can be determined. *(deprecated)*
