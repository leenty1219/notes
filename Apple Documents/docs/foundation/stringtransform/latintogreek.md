---
title: "latinToGreek"
path: /documentation/foundation/stringtransform/latintogreek
url: https://developer.apple.com/documentation/foundation/stringtransform/latintogreek
kind: property
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# latinToGreek

*Type Property*

A constant containing the transliteration of a string from Latin script to Greek script.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let latinToGreek: StringTransform
```

## Discussion

This transformation is reversible.

For example, the string “Ellēnikó alphábēto‎” transliterates to “Ελληνικό αλφάβητο”.

This is equivalent to [`kCFStringTransformLatinGreek`](../../corefoundation/kcfstringtransformlatingreek.md).

## See Also

### Transliteration

- [`toLatin`](tolatin.md) — A constant containing the transliteration of a string from any script to Latin script.
- [`latinToArabic`](latintoarabic.md) — A constant containing the transliteration of a string from Latin script to Arabic script.
- [`latinToCyrillic`](latintocyrillic.md) — A constant containing the transliteration of a string from Latin script to Cyrillic script.
- [`latinToHangul`](latintohangul.md) — A constant containing the transliteration of a string from Latin script to Hangul script.
- [`latinToHebrew`](latintohebrew.md) — A constant containing the transliteration of a string from Latin script to Hebrew script.
- [`latinToHiragana`](latintohiragana.md) — A constant containing the transliteration of a string from Latin script to Hiragana script.
- [`latinToKatakana`](latintokatakana.md) — A constant containing the transliteration of a string from Latin script to Katakana script.
- [`latinToThai`](latintothai.md) — A constant containing the transliteration of a string from Latin script to Thai script.
- [`hiraganaToKatakana`](hiraganatokatakana.md) — A constant containing the transliteration of a string from Hiragana script to Katakana script.
- [`mandarinToLatin`](mandarintolatin.md) — A constant containing the transliteration of a string from Han script to Latin.
