---
title: "mandarinToLatin"
path: /documentation/foundation/stringtransform/mandarintolatin
url: https://developer.apple.com/documentation/foundation/stringtransform/mandarintolatin
kind: property
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# mandarinToLatin

*Type Property*

A constant containing the transliteration of a string from Han script to Latin.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let mandarinToLatin: StringTransform
```

## Discussion

For example, the string “hàn zì” transliterates to “汉字”.

This is equivalent to [`kCFStringTransformMandarinLatin`](../../corefoundation/kcfstringtransformmandarinlatin.md).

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
- [`hiraganaToKatakana`](hiraganatokatakana.md) — A constant containing the transliteration of a string from Hiragana script to Katakana script.
- [`fullwidthToHalfwidth`](fullwidthtohalfwidth.md) — A constant containing the transformation of a string from full-width CJK characters to half-width forms.
- [`toXMLHex`](toxmlhex.md) — A constant containing the transformation of a string from characters to XML hexadecimal escape codes.
- [`toUnicodeName`](tounicodename.md) — An identifier for a transform that converts characters to Unicode names.
- [`stripCombiningMarks`](stripcombiningmarks.md) — A constant containing the transformation of a string by removing combining marks.
- [`stripDiacritics`](stripdiacritics.md) — A constant containing the transformation of a string by removing diacritics.
