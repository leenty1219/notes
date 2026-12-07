---
title: "lemma"
path: /documentation/foundation/nslinguistictagscheme/lemma
url: https://developer.apple.com/documentation/foundation/nslinguistictagscheme/lemma
kind: property
module: Foundation
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# lemma

*Type Property*

Supplies a stem form of a word token, if known.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
static let lemma: NSLinguisticTagScheme
```

## Discussion

For example, the stem of the English word “reading” is “read”.

## See Also

### Schemes

- [`tokenType`](tokentype.md) — Classifies tokens according to their broad type:  word, punctuation, or whitespace. *(deprecated)*
- [`lexicalClass`](lexicalclass.md) — Classifies tokens according to class:  part of speech, type of punctuation, or whitespace. *(deprecated)*
- [`nameType`](nametype.md) — Classifies tokens according to whether they are part of a named entity. *(deprecated)*
- [`nameTypeOrLexicalClass`](nametypeorlexicalclass.md) — Classifies tokens corresponding to names according to [`nameType`](nametype.md), and classifies all other tokens according to [`lexicalClass`](lexicalclass.md). *(deprecated)*
- [`language`](language.md) — Supplies the language for a token, if one can be determined. *(deprecated)*
- [`script`](script.md) — Supplies the script for a token, if one can be determined. *(deprecated)*
