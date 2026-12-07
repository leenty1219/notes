---
title: "StringTransform"
path: /documentation/foundation/stringtransform
url: https://developer.apple.com/documentation/foundation/stringtransform
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# StringTransform

*Structure*

Constants representing an ICU string transform.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct StringTransform
```

## Discussion

These constants are used by the [`NSString`](nsstring.md) method [`applyingTransform(_:reverse:)`](nsstring/applyingtransform(__reverse_)~13a955.md).

## Topics

### Transliteration

- [`toLatin`](stringtransform/tolatin.md) — A constant containing the transliteration of a string from any script to Latin script.
- [`latinToArabic`](stringtransform/latintoarabic.md) — A constant containing the transliteration of a string from Latin script to Arabic script.
- [`latinToCyrillic`](stringtransform/latintocyrillic.md) — A constant containing the transliteration of a string from Latin script to Cyrillic script.
- [`latinToGreek`](stringtransform/latintogreek.md) — A constant containing the transliteration of a string from Latin script to Greek script.
- [`latinToHangul`](stringtransform/latintohangul.md) — A constant containing the transliteration of a string from Latin script to Hangul script.
- [`latinToHebrew`](stringtransform/latintohebrew.md) — A constant containing the transliteration of a string from Latin script to Hebrew script.
- [`latinToHiragana`](stringtransform/latintohiragana.md) — A constant containing the transliteration of a string from Latin script to Hiragana script.
- [`latinToKatakana`](stringtransform/latintokatakana.md) — A constant containing the transliteration of a string from Latin script to Katakana script.
- [`latinToThai`](stringtransform/latintothai.md) — A constant containing the transliteration of a string from Latin script to Thai script.
- [`hiraganaToKatakana`](stringtransform/hiraganatokatakana.md) — A constant containing the transliteration of a string from Hiragana script to Katakana script.
- [`mandarinToLatin`](stringtransform/mandarintolatin.md) — A constant containing the transliteration of a string from Han script to Latin.

### Diacritic and Combining Mark Removal

- [`stripDiacritics`](stringtransform/stripdiacritics.md) — A constant containing the transformation of a string by removing diacritics.
- [`stripCombiningMarks`](stringtransform/stripcombiningmarks.md) — A constant containing the transformation of a string by removing combining marks.

### Halfwidth and Fullwidth Form Conversion

- [`fullwidthToHalfwidth`](stringtransform/fullwidthtohalfwidth.md) — A constant containing the transformation of a string from full-width CJK characters to half-width forms.

### Character Representation

- [`toUnicodeName`](stringtransform/tounicodename.md) — An identifier for a transform that converts characters to Unicode names.
- [`toXMLHex`](stringtransform/toxmlhex.md) — A constant containing the transformation of a string from characters to XML hexadecimal escape codes.

### Initializers

- [`init(_:)`](stringtransform/init(__)~00a2b9.md)
- [`init(rawValue:)`](stringtransform/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Transforming Strings

- [`applyingTransform(_:reverse:)`](nsstring/applyingtransform(__reverse_)~13a955.md) — Returns a new string by applying a specified transform to the string.
