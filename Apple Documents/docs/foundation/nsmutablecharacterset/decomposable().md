---
title: "decomposable()"
path: /documentation/foundation/nsmutablecharacterset/decomposable()
url: https://developer.apple.com/documentation/foundation/nsmutablecharacterset/decomposable()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# decomposable()

*Type Method*

Returns a character set containing individual Unicode characters that can also be represented as composed character sequences (such as for letters with accents), by the definition of “standard decomposition” in version 3.2 of the Unicode character encoding standard.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func decomposable() -> NSMutableCharacterSet
```

## See Also

### Getting Standard Character Sets

- [`alphanumeric()`](alphanumeric().md) — Returns a character set containing the characters in Unicode General Categories L*, M*, and N*.
- [`capitalizedLetter()`](capitalizedletter().md) — Returns a character set containing the characters in Unicode General Category Lt.
- [`control()`](control().md) — Returns a character set containing the characters in Unicode General Category Cc and Cf.
- [`decimalDigit()`](decimaldigit().md) — Returns a character set containing the characters in the category of decimal numbers.
- [`illegal()`](illegal().md) — Returns a character set containing values in the category of Non-Characters or that have not yet been defined in version 3.2 of the Unicode standard.
- [`letter()`](letter().md) — Returns a character set containing the characters in Unicode General Category L* & M*.
- [`lowercaseLetter()`](lowercaseletter().md) — Returns a character set containing the characters in Unicode General Category Ll.
- [`newline()`](newline().md) — Returns a character set containing the newline characters (`U+000A` ~ `U+000D`, `U+0085`, `U+2028`, and `U+2029`).
- [`nonBase()`](nonbase().md) — Returns a character set containing the characters in Unicode General Category M*.
- [`punctuation()`](punctuation().md) — Returns a character set containing the characters in Unicode General Category P*.
- [`symbol()`](symbol().md) — Returns a character set containing the characters in Unicode General Category S*.
- [`uppercaseLetter()`](uppercaseletter().md) — Returns a character set containing the characters in Unicode General Category Lu and Lt.
- [`whitespaceAndNewline()`](whitespaceandnewline().md) — Returns a character set containing characters in Unicode General Category Z*, `U+000A` ~ `U+000D`, and `U+0085`.
- [`whitespace()`](whitespace().md) — Returns a character set containing the characters in Unicode General Category Zs and `CHARACTER TABULATION` (`U+0009`).
