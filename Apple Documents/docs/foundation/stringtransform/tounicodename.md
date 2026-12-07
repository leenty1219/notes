---
title: "toUnicodeName"
path: /documentation/foundation/stringtransform/tounicodename
url: https://developer.apple.com/documentation/foundation/stringtransform/tounicodename
kind: property
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# toUnicodeName

*Type Property*

An identifier for a transform that converts characters to Unicode names.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let toUnicodeName: StringTransform
```

## Discussion

For example, the string “🐶🐮” transforms to `"``\N{DOG FACE}\N{COW FACE}"` .

Passing this constant to the [`applyTransform(_:reverse:range:updatedRange:)`](../nsmutablestring/applytransform(__reverse_range_updatedrange_)~6937df.md) method is equivalent to passing [`kCFStringTransformToUnicodeName`](../../corefoundation/kcfstringtransformtounicodename.md) to [`CFStringTransform(_:_:_:_:)`](../../corefoundation/cfstringtransform(________)~669e37.md).

> **Note**
>
>  The result of a forward transformation delimits each Unicode name with enclosing curly braces and the leading character sequence `"\N"`. In some programming languages, `"\N{...}"` is used as an escape sequence for Unicode characters in strings and regular expressions; this isn’t supported in Swift or Objective-C. To perform the reverse transform of a string literal in Swift or Objective-C, escape the leading backslash (`"\\N{...}"`) for each Unicode name.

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
- [`fullwidthToHalfwidth`](fullwidthtohalfwidth.md) — A constant containing the transformation of a string from full-width CJK characters to half-width forms.
- [`toXMLHex`](toxmlhex.md) — A constant containing the transformation of a string from characters to XML hexadecimal escape codes.
- [`stripCombiningMarks`](stripcombiningmarks.md) — A constant containing the transformation of a string by removing combining marks.
- [`stripDiacritics`](stripdiacritics.md) — A constant containing the transformation of a string by removing diacritics.
