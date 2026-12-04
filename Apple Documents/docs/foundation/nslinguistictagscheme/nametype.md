---
title: "nameType"
path: /documentation/foundation/nslinguistictagscheme/nametype
url: https://developer.apple.com/documentation/foundation/nslinguistictagscheme/nametype
kind: property
module: Foundation
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# nameType

*Type Property*

Classifies tokens according to whether they are part of a named entity.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
static let nameType: NSLinguisticTagScheme
```

## Mentioned in

- [Identifying People, Places, and Organizations](../identifying-people-places-and-organizations.md)

## Discussion

For possible values, see Name Types.

## See Also

### Schemes

- [`tokenType`](tokentype.md) — Classifies tokens according to their broad type:  word, punctuation, or whitespace. *(deprecated)*
- [`lexicalClass`](lexicalclass.md) — Classifies tokens according to class:  part of speech, type of punctuation, or whitespace. *(deprecated)*
- [`nameTypeOrLexicalClass`](nametypeorlexicalclass.md) — Classifies tokens corresponding to names according to [`nameType`](nametype.md), and classifies all other tokens according to [`lexicalClass`](lexicalclass.md). *(deprecated)*
- [`lemma`](lemma.md) — Supplies a stem form of a word token, if known. *(deprecated)*
- [`language`](language.md) — Supplies the language for a token, if one can be determined. *(deprecated)*
- [`script`](script.md) — Supplies the script for a token, if one can be determined. *(deprecated)*
