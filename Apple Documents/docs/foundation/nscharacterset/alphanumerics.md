---
title: "alphanumerics"
path: /documentation/foundation/nscharacterset/alphanumerics
url: https://developer.apple.com/documentation/foundation/nscharacterset/alphanumerics
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# alphanumerics

*Type Property*

A character set containing the characters in Unicode General Categories L*, M*, and N*.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var alphanumerics: CharacterSet { get }
```

## Return Value

A character set containing all the alphanumeric characters.

## Discussion

Informally, this set is the set of all characters used as basic units of alphabets, syllabaries, ideographs, and digits.

## See Also

### Related Documentation

- [String Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Strings/introStrings.html#//apple_ref/doc/uid/10000035i)

### Getting Standard Character Sets

- [`capitalizedLetters`](capitalizedletters.md) — A character set containing the characters in Unicode General Category Lt.
- [`controlCharacters`](controlcharacters.md) — A character set containing the characters in Unicode General Category Cc and Cf.
- [`decimalDigits`](decimaldigits.md) — A character set containing the characters in the category of Decimal Numbers.
- [`decomposables`](decomposables.md) — A character set containing individual Unicode characters that can also be represented as composed character sequences (such as for letters with accents), by the definition of “standard decomposition” in version 3.2 of the Unicode charact...
- [`illegalCharacters`](illegalcharacters.md) — A character set containing values in the category of Non-Characters or that have not yet been defined in version 3.2 of the Unicode standard.
- [`letters`](letters.md) — A character set containing the characters in Unicode General Category L* & M*.
- [`lowercaseLetters`](lowercaseletters.md) — A character set containing the characters in Unicode General Category Ll.
- [`newlines`](newlines.md) — A character set containing the newline characters (`U+000A` ~ `U+000D`, `U+0085`, `U+2028`, and `U+2029`).
- [`nonBaseCharacters`](nonbasecharacters.md) — A character set containing the characters in Unicode General Category M*.
- [`punctuationCharacters`](punctuationcharacters.md) — A character set containing the characters in Unicode General Category P*.
- [`symbols`](symbols.md) — A character set containing the characters in Unicode General Category S*.
- [`uppercaseLetters`](uppercaseletters.md) — A character set containing the characters in Unicode General Category Lu and Lt.
- [`whitespacesAndNewlines`](whitespacesandnewlines.md) — A character set containing characters in Unicode General Category Z*, `U+000A` ~ `U+000D`, and `U+0085`.
- [`whitespaces`](whitespaces.md) — A character set containing the characters in Unicode General Category Zs and `CHARACTER TABULATION` (`U+0009`).
