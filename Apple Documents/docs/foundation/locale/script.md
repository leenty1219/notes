---
title: "Locale.Script"
path: /documentation/foundation/locale/script
url: https://developer.apple.com/documentation/foundation/locale/script
kind: struct
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# Locale.Script

*Structure*

The written script used with a given language.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct Script
```

## Topics

### Creating a script

- [`init(_:)`](script/init(__)~00a2b9.md) — Creates a script from a BCP 47 identifier.
- [`init(stringLiteral:)`](script/init(stringliteral_)~548cd7.md) — Creates a script from a BCP 47 identifier as a string literal.

### Examining script properties

- [`identifier`](script/identifier.md)

### Using defined scripts

- [`unknown`](script/unknown.md) — Represents an uncoded script

### Instance Properties

- [`isISOScript`](script/isisoscript.md) — Returns if the script is an ISO 15924 script

### Type Properties

- [`adlam`](script/adlam.md)
- [`arabic`](script/arabic.md)
- [`arabicNastaliq`](script/arabicnastaliq.md)
- [`armenian`](script/armenian.md)
- [`bangla`](script/bangla.md)
- [`cherokee`](script/cherokee.md)
- [`cyrillic`](script/cyrillic.md)
- [`devanagari`](script/devanagari.md)
- [`ethiopic`](script/ethiopic.md)
- [`georgian`](script/georgian.md)
- [`greek`](script/greek.md)
- [`gujarati`](script/gujarati.md)
- [`gurmukhi`](script/gurmukhi.md)
- [`hanSimplified`](script/hansimplified.md)
- [`hanTraditional`](script/hantraditional.md)
- [`hanifiRohingya`](script/hanifirohingya.md)
- [`hebrew`](script/hebrew.md)
- [`hiragana`](script/hiragana.md)
- [`japanese`](script/japanese.md)
- [`kannada`](script/kannada.md)
- [`katakana`](script/katakana.md)
- [`khmer`](script/khmer.md)
- [`korean`](script/korean.md)
- [`lao`](script/lao.md)
- [`latin`](script/latin.md)
- [`malayalam`](script/malayalam.md)
- [`meiteiMayek`](script/meiteimayek.md)
- [`myanmar`](script/myanmar.md)
- [`odia`](script/odia.md)
- [`olChiki`](script/olchiki.md)
- [`sinhala`](script/sinhala.md)
- [`syriac`](script/syriac.md)
- [`tamil`](script/tamil.md)
- [`telugu`](script/telugu.md)
- [`thaana`](script/thaana.md)
- [`thai`](script/thai.md)
- [`tibetan`](script/tibetan.md)

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByExtendedGraphemeClusterLiteral`](../../swift/expressiblebyextendedgraphemeclusterliteral.md) — A type that can be initialized with a string literal containing a single extended grapheme cluster.
- [`ExpressibleByStringLiteral`](../../swift/expressiblebystringliteral.md) — A type that can be initialized with a string literal.
- [`ExpressibleByUnicodeScalarLiteral`](../../swift/expressiblebyunicodescalarliteral.md) — A type that can be initialized with a string literal containing a single Unicode scalar value.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Examining language properties

- [`languageCode`](language-swift.struct/languagecode.md) — The language code that identifies the language.
- [`Locale.LanguageCode`](languagecode-swift.struct.md) — An alphabetical code associated with a language.
- [`region`](language-swift.struct/region.md) — The region used with the language.
- [`Locale.Region`](region-swift.struct.md) — A type that represents a geographic region, for use in specifying a locale or language.
- [`script`](language-swift.struct/script.md) — The written script of the language.
- [`characterDirection`](language-swift.struct/characterdirection.md) — The ordering of characters within a line.
- [`Locale.LanguageDirection`](languagedirection.md) — An alias for the standard set of language directions.
