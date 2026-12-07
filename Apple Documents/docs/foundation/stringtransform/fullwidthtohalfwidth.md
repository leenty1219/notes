---
title: "fullwidthToHalfwidth"
path: /documentation/foundation/stringtransform/fullwidthtohalfwidth
url: https://developer.apple.com/documentation/foundation/stringtransform/fullwidthtohalfwidth
kind: property
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fullwidthToHalfwidth

*Type Property*

A constant containing the transformation of a string from full-width CJK characters to half-width forms.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let fullwidthToHalfwidth: StringTransform
```

## Discussion

This transformation is reversible.

For example, the string “マット” transforms to “ﾏｯﾄ”.

This is equivalent to [`kCFStringTransformFullwidthHalfwidth`](../../corefoundation/kcfstringtransformfullwidthhalfwidth.md).

## See Also

### Constants

- [`latinToKatakana`](latintokatakana.md) — A constant containing the transliteration of a string from Latin script to Katakana script.
- [`latinToHiragana`](latintohiragana.md) — A constant containing the transliteration of a string from Latin script to Hiragana script.
- [`latinToHangul`](latintohangul.md) — A constant containing the transliteration of a string from Latin script to Hangul script.
- [`latinToArabic`](latintoarabic.md) — A constant containing the transliteration of a string from Latin script to Arabic script.
- [`latinToHebrew`](latintohebrew.md) — A constant containing the transliteration of a string from Latin script to Hebrew script.
- [`latinToThai`](latintothai.md) — A constant containing the transliteration of a string from Latin script to Thai script.
- [`latinToCyrillic`](latintocyrillic.md) — A constant containing the transliteration of a string from Latin script to Cyrillic script.
- [`toLatin`](tolatin.md) — A constant containing the transliteration of a string from any script to Latin script.
- [`mandarinToLatin`](mandarintolatin.md) — A constant containing the transliteration of a string from Han script to Latin.
- [`hiraganaToKatakana`](hiraganatokatakana.md) — A constant containing the transliteration of a string from Hiragana script to Katakana script.
- [`toXMLHex`](toxmlhex.md) — A constant containing the transformation of a string from characters to XML hexadecimal escape codes.
- [`toUnicodeName`](tounicodename.md) — An identifier for a transform that converts characters to Unicode names.
- [`stripCombiningMarks`](stripcombiningmarks.md) — A constant containing the transformation of a string by removing combining marks.
- [`stripDiacritics`](stripdiacritics.md) — A constant containing the transformation of a string by removing diacritics.
