---
title: "NSMutableString"
path: /documentation/foundation/nsmutablestring
url: https://developer.apple.com/documentation/foundation/nsmutablestring
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMutableString

*Class*

A dynamic plain-text Unicode string object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSMutableString
```

## Overview

In Swift, you can use this type instead of a [`String`](../swift/string.md) in cases that require reference semantics.

The `NSMutableString` class declares the programmatic interface to an object that manages a mutable string—that is, a string whose contents can be edited—that conceptually represents an array of Unicode characters. To construct and manage an immutable string—or a string that cannot be changed after it has been created—use an object of the [`NSString`](nsstring.md) class.

The `NSMutableString` class adds one primitive method—[`replaceCharacters(in:with:)`](nsmutablestring/replacecharacters(in_with_)~c3d4ec.md)—to the basic string-handling behavior inherited from `NSString`. All other methods that modify a string work through this method. For example, [`insert(_:at:)`](nsmutablestring/insert(__at_)~2422c5.md) simply replaces the characters in a range of `0` length, while [`deleteCharacters(in:)`](nsmutablestring/deletecharacters(in_)~d79d0a.md) replaces the characters in a given range with no characters.

NSMutableString is “toll-free bridged” with its Core Foundation counterpart, [`CFMutableString`](../corefoundation/cfmutablestring.md). See [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2) for more information.

## Topics

### Creating and Initializing a Mutable String

- [`init(capacity:)`](nsmutablestring/init(capacity_)~5a10cc.md) — Returns an `NSMutableString` object initialized with initial storage for a given number of characters,

### Modifying a String

- [`append(_:)`](nsmutablestring/append(__)~1fd0af.md) — Adds to the end of the receiver the characters of a given string.
- [`applyTransform(_:reverse:range:updatedRange:)`](nsmutablestring/applytransform(__reverse_range_updatedrange_)~6937df.md) — Transliterates the receiver by applying a specified ICU string transform.
- [`deleteCharacters(in:)`](nsmutablestring/deletecharacters(in_)~d79d0a.md) — Removes from the receiver the characters in a given range.
- [`insert(_:at:)`](nsmutablestring/insert(__at_)~2422c5.md) — Inserts into the receiver the characters of a given string at a given location.
- [`replaceCharacters(in:with:)`](nsmutablestring/replacecharacters(in_with_)~c3d4ec.md) — Replaces the characters from `range` with those in `aString`.
- [`replaceOccurrences(of:with:options:range:)`](nsmutablestring/replaceoccurrences(of_with_options_range_)~36cecb.md) — Replaces all occurrences of a given string in a given range with another given string, returning the number of replacements.
- [`setString(_:)`](nsmutablestring/setstring(__)~2de5d8.md) — Replaces the characters of the receiver with those in a given string.

### Constants

- [String Transformations](string-transformations.md) — These constants specify transforms used by the [`applyTransform(_:reverse:range:updatedRange:)`](nsmutablestring/applytransform(__reverse_range_updatedrange_)~6937df.md) method.

### Instance Methods

- [`appendFormat(_:_:)`](nsmutablestring/appendformat(____)~3cf112.md)

## Relationships

### Inherits From

- [`NSString`](nsstring.md) — A static, plain-text Unicode string object.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByExtendedGraphemeClusterLiteral`](../swift/expressiblebyextendedgraphemeclusterliteral.md) — A type that can be initialized with a string literal containing a single extended grapheme cluster.
- [`ExpressibleByStringLiteral`](../swift/expressiblebystringliteral.md) — A type that can be initialized with a string literal.
- [`ExpressibleByUnicodeScalarLiteral`](../swift/expressiblebyunicodescalarliteral.md) — A type that can be initialized with a string literal containing a single Unicode scalar value.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSItemProviderReading`](nsitemproviderreading.md) — The protocol for implementing a class to allow an item provider to create an instance of the class.
- [`NSItemProviderWriting`](nsitemproviderwriting.md) — The protocol for implementing a class to allow an item provider to retrieve data from an instance of the class.
- [`NSMutableCopying`](nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
