---
title: "NSMutableCharacterSet"
path: /documentation/foundation/nsmutablecharacterset
url: https://developer.apple.com/documentation/foundation/nsmutablecharacterset
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMutableCharacterSet

*Class*

An object representing a mutable set of Unicode character values for use in search operations.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSMutableCharacterSet
```

## Overview

In Swift, this object bridges to [`CharacterSet`](characterset.md); use [`NSMutableCharacterSet`](nsmutablecharacterset.md) when you need reference semantics or other Foundation-specific behavior.

The `NSMutableCharacterSet` class declares the programmatic interface to objects that manage a modifiable set of Unicode characters. You can add or remove characters from a mutable character set as numeric values in `NSRange` structures or as character values in strings, combine character sets by union or intersection, and invert a character set.

Mutable character sets are less efficient to use than immutable character sets. If you don’t need to change a character set after creating it, create an immutable copy with `copy` and use that.

`NSMutableCharacterSet` defines no primitive methods. Subclasses must implement all methods declared by this class in addition to the primitives of [`NSCharacterSet`](nscharacterset.md). They must also implement [`mutableCopy(with:)`](nsmutablecopying/mutablecopy(with_)~c79e23.md).

`NSMutableCharacterSet` is “toll-free bridged” with its Core Foundation counterpart, [`CFMutableCharacterSet`](../corefoundation/cfmutablecharacterset.md). See [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2) for more information.

> **Important**
>
>  The Swift overlay to the Foundation framework provides the [`CharacterSet`](characterset.md) structure, which bridges to the [`NSMutableCharacterSet`](nsmutablecharacterset.md) class and its immutable superclass, [`NSCharacterSet`](nscharacterset.md).  For more information about value types, see [Working with Foundation Types](../swift/working-with-foundation-types.md).

## Topics

### Getting Standard Character Sets

- [`alphanumeric()`](nsmutablecharacterset/alphanumeric().md) — Returns a character set containing the characters in Unicode General Categories L*, M*, and N*.
- [`capitalizedLetter()`](nsmutablecharacterset/capitalizedletter().md) — Returns a character set containing the characters in Unicode General Category Lt.
- [`control()`](nsmutablecharacterset/control().md) — Returns a character set containing the characters in Unicode General Category Cc and Cf.
- [`decimalDigit()`](nsmutablecharacterset/decimaldigit().md) — Returns a character set containing the characters in the category of decimal numbers.
- [`decomposable()`](nsmutablecharacterset/decomposable().md) — Returns a character set containing individual Unicode characters that can also be represented as composed character sequences (such as for letters with accents), by the definition of “standard decomposition” in version 3.2 of the Unicode...
- [`illegal()`](nsmutablecharacterset/illegal().md) — Returns a character set containing values in the category of Non-Characters or that have not yet been defined in version 3.2 of the Unicode standard.
- [`letter()`](nsmutablecharacterset/letter().md) — Returns a character set containing the characters in Unicode General Category L* & M*.
- [`lowercaseLetter()`](nsmutablecharacterset/lowercaseletter().md) — Returns a character set containing the characters in Unicode General Category Ll.
- [`newline()`](nsmutablecharacterset/newline().md) — Returns a character set containing the newline characters (`U+000A` ~ `U+000D`, `U+0085`, `U+2028`, and `U+2029`).
- [`nonBase()`](nsmutablecharacterset/nonbase().md) — Returns a character set containing the characters in Unicode General Category M*.
- [`punctuation()`](nsmutablecharacterset/punctuation().md) — Returns a character set containing the characters in Unicode General Category P*.
- [`symbol()`](nsmutablecharacterset/symbol().md) — Returns a character set containing the characters in Unicode General Category S*.
- [`uppercaseLetter()`](nsmutablecharacterset/uppercaseletter().md) — Returns a character set containing the characters in Unicode General Category Lu and Lt.
- [`whitespaceAndNewline()`](nsmutablecharacterset/whitespaceandnewline().md) — Returns a character set containing characters in Unicode General Category Z*, `U+000A` ~ `U+000D`, and `U+0085`.
- [`whitespace()`](nsmutablecharacterset/whitespace().md) — Returns a character set containing the characters in Unicode General Category Zs and `CHARACTER TABULATION` (`U+0009`).

### Creating Custom Character Sets

- [`init(charactersIn:)`](nsmutablecharacterset/init(charactersin_)~8d3746.md) — Returns a character set containing the characters in a given string.
- [`init(range:)`](nsmutablecharacterset/init(range_)~7e843b.md) — Returns a character set containing characters with Unicode values in a given range.
- [`init(bitmapRepresentation:)`](nsmutablecharacterset/init(bitmaprepresentation_)~be2075.md) — Returns a character set containing characters determined by a given bitmap representation.
- [`init(contentsOfFile:)`](nsmutablecharacterset/init(contentsoffile_)~e5815b.md) — Returns a character set read from the bitmap representation stored in the file a given path.

### Adding and Removing Characters

- [`addCharacters(in:)`](nsmutablecharacterset/addcharacters(in_)-4ppyw~98d706.md) — Adds to the receiver the characters whose Unicode values are in a given range.
- [`removeCharacters(in:)`](nsmutablecharacterset/removecharacters(in_)-70nqp~e52a77.md) — Removes from the receiver the characters whose Unicode values are in a given range.
- [`addCharacters(in:)`](nsmutablecharacterset/addcharacters(in_)-7q02~59a706.md) — Adds to the receiver the characters in a given string.
- [`removeCharacters(in:)`](nsmutablecharacterset/removecharacters(in_)-762gt~b28494.md) — Removes from the receiver the characters in a given string.

### Combining Character Sets

- [`formIntersection(with:)`](nsmutablecharacterset/formintersection(with_)~f2fe48.md) — Modifies the receiver so it contains only characters that exist in both the receiver and another set.
- [`formUnion(with:)`](nsmutablecharacterset/formunion(with_)~c7155b.md) — Modifies the receiver so it contains all characters that exist in either the receiver or another set.

### Inverting a Character Set

- [`invert()`](nsmutablecharacterset/invert().md) — Replaces all the characters in the receiver with all the characters it didn’t previously contain.

## Relationships

### Inherits From

- [`NSCharacterSet`](nscharacterset.md) — An object representing a fixed set of Unicode character values for use in search operations.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSMutableCopying`](nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
