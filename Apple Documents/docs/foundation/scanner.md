---
title: "Scanner"
path: /documentation/foundation/scanner
url: https://developer.apple.com/documentation/foundation/scanner
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Scanner

*Class*

A string parser that scans for substrings or characters in a character set, and for numeric values from decimal, hexadecimal, and floating-point representations.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class Scanner
```

## Overview

A [`Scanner`](scanner.md) object interprets and converts the characters of a [`String`](../swift/string.md) into number and string values. You assign the scanner’s string when you create the scanner, and the scanner progresses through the characters of that string from beginning to end as you request items.

Because of the nature of class clusters, a scanner object isn’t an actual instance of the [`Scanner`](scanner.md) class, but is one of its private subclasses. Although a scanner object’s class is private, its interface is public, as declared by this abstract superclass, [`Scanner`](scanner.md). The objects you create using this class are referred to as scanner objects (and when no confusion will result, merely as scanners).

To set a [`Scanner`](scanner.md) object to ignore a set of characters as it scans the string, use the [`charactersToBeSkipped`](scanner/characterstobeskipped.md) property. Characters in the skip set are skipped over before the target is scanned. The default set of characters to skip is the whitespace and newline character set.

To retrieve the unscanned remainder of the string, use `scanner.string.substring(from: scanner.scanLocation)`.

## Topics

### Creating a Scanner

- [`localizedScanner(with:)`](scanner/localizedscanner(with_)~253d21.md) — Returns an `NSScanner` object that scans a given string according to the user’s default locale.
- [`init(string:)`](scanner/init(string_)~61b880.md) — Returns an `NSScanner` object initialized to scan a given string.

### Getting a Scanner’s String

- [`string`](scanner/string.md) — The string the scanner will scan.

### Configuring a Scanner

- [`scanLocation`](scanner/scanlocation.md) — The character position at which the receiver will begin its next scanning operation. *(deprecated)*
- [`caseSensitive`](scanner/casesensitive.md) — Flag that indicates whether the receiver distinguishes case in the characters it scans.
- [`charactersToBeSkipped`](scanner/characterstobeskipped.md) — Character set containing the characters the scanner ignores when looking for a scannable element.
- [`locale`](scanner/locale.md) — The locale to use when scanning.

### Scanning Characters and Strings

- [`scanCharacters(from:into:)`](scanner/scancharacters(from_into_)~ef51a7.md) — Scans the string as long as characters from a given character set are encountered, accumulating characters into a string that’s returned by reference. *(deprecated)*
- [`scanUpToCharacters(from:into:)`](scanner/scanuptocharacters(from_into_)~d66592.md) — Scans the string until a character from a given character set is encountered, accumulating characters into a string that’s returned by reference. *(deprecated)*
- [`scanString(_:into:)`](scanner/scanstring(__into_)~860996.md) — Scans a given string, returning an equivalent string object by reference if a match is found. *(deprecated)*
- [`scanUpTo(_:into:)`](scanner/scanupto(__into_)~64e510.md) — Scans the string until a given string is encountered, accumulating characters into a string that’s returned by reference. *(deprecated)*

### Scanning Numeric Values

- [`scanDecimal(_:)`](scanner/scandecimal(__)~7b3db4.md) — Scans for an `NSDecimal` value, returning a found value by reference. *(deprecated)*
- [`scanDouble(_:)`](scanner/scandouble(__)~8ef4e3.md) — Scans for a double value, returning a found value by reference. *(deprecated)*
- [`scanFloat(_:)`](scanner/scanfloat(__)~e5f815.md) — Scans for a float value, returning a found value by reference. *(deprecated)*
- [`scanHexDouble(_:)`](scanner/scanhexdouble(__)~492d3f.md) — Scans for a double value from a hexadecimal representation, returning a found value by reference.
- [`scanHexFloat(_:)`](scanner/scanhexfloat(__)~757bf9.md) — Scans for a double value from a hexadecimal representation, returning a found value by reference.
- [`scanHexInt32(_:)`](scanner/scanhexint32(__)~bd09d1.md) — Scans for an unsigned value from a hexadecimal representation, returning a found value by reference. *(deprecated)*
- [`scanHexInt64(_:)`](scanner/scanhexint64(__)~5512eb.md) — Scans for a long long value from a hexadecimal representation, returning a found value by reference.
- [`scanInt(_:)`](scanner/scanint(__)~b1b18f.md) — Scans for an NSInteger value from a decimal representation, returning a found value by reference
- [`scanInt32(_:)`](scanner/scanint32(__)~19e7ea.md) — Scans for an int value from a decimal representation, returning a found value by reference. *(deprecated)*
- [`scanInt64(_:)`](scanner/scanint64(__)~dfcf81.md) — Scans for a long long value from a decimal representation, returning a found value by reference.
- [`scanUnsignedLongLong(_:)`](scanner/scanunsignedlonglong(__)~d983de.md) — Scans for an unsigned long long value from a decimal representation, returning a found value by reference.

### Monitoring Scanner Progress

- [`isAtEnd`](scanner/isatend.md) — Flag that indicates whether the receiver has exhausted all significant characters.

### Instance Properties

- [`currentIndex`](scanner/currentindex.md)

### Instance Methods

- [`scanCharacter()`](scanner/scancharacter().md)
- [`scanCharacters(from:)`](scanner/scancharacters(from_)~dc5d47.md)
- [`scanDecimal()`](scanner/scandecimal().md)
- [`scanDouble(representation:)`](scanner/scandouble(representation_)~9bb7f6.md)
- [`scanFloat(representation:)`](scanner/scanfloat(representation_)~968b73.md)
- [`scanInt(representation:)`](scanner/scanint(representation_)~afea40.md)
- [`scanInt32(representation:)`](scanner/scanint32(representation_)~178777.md)
- [`scanInt64(representation:)`](scanner/scanint64(representation_)~703701.md)
- [`scanString(_:)`](scanner/scanstring(__)~3264e1.md)
- [`scanUInt64(representation:)`](scanner/scanuint64(representation_)~289184.md)
- [`scanUpToCharacters(from:)`](scanner/scanuptocharacters(from_)~008620.md)
- [`scanUpToString(_:)`](scanner/scanuptostring(__)~660ab3.md)

### Enumerations

- [`Scanner.NumberRepresentation`](scanner/numberrepresentation.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Pattern Matching

- [`NSRegularExpression`](nsregularexpression.md) — An immutable representation of a compiled regular expression that you apply to Unicode strings.
- [`NSDataDetector`](nsdatadetector.md) — A specialized regular expression object that matches natural language text for predefined data patterns.
- [`NSTextCheckingResult`](nstextcheckingresult.md) — An occurrence of textual content found during the analysis of a block of text, such as when matching a regular expression.
- [`NSNotFound`](nsnotfound-4qp9h.md) — A value indicating that a requested item couldn’t be found or doesn’t exist.
