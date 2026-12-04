---
title: "NSTextCheckingResult"
path: /documentation/foundation/nstextcheckingresult
url: https://developer.apple.com/documentation/foundation/nstextcheckingresult
kind: class
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSTextCheckingResult

*Class*

An occurrence of textual content found during the analysis of a block of text, such as when matching a regular expression.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSTextCheckingResult
```

## Overview

On both iOS and macOS, instances of [`NSTextCheckingResult`](nstextcheckingresult.md) are returned by the [`NSRegularExpression`](nsregularexpression.md) class and the [`NSDataDetector`](nsdatadetector.md) class to indicate the discovery of content. In those cases, what is found may be a match for a regular expression or a date, address, phone number, and so on. In macOS, instances of `NSTextCheckingResult` are returned by the [`NSSpellChecker`](../appkit/nsspellchecker.md) object to describe the results of spelling, grammar, or text-substitution actions.

## Topics

### Text Checking Type Range and Type

- [`range`](nstextcheckingresult/range.md) — Returns the range of the result that the receiver represents.
- [`resultType`](nstextcheckingresult/resulttype.md) — Returns the text checking result type that the receiver represents.
- [`numberOfRanges`](nstextcheckingresult/numberofranges.md) — Returns the number of ranges.
- [`range(at:)`](nstextcheckingresult/range(at_)~b3a308.md) — Returns the result type that the range represents.

### Text Checking Results for Text Replacement

- [`replacementCheckingResult(range:replacementString:)`](nstextcheckingresult/replacementcheckingresult(range_replacementstring_)~88b75b.md) — Creates and returns a text checking result with the specified replacement string.
- [`replacementString`](nstextcheckingresult/replacementstring.md) — A replacement string from one of a number of replacement checking results.

### Text Checking Results for Regular Expressions

- [`regularExpressionCheckingResult(ranges:count:regularExpression:)`](nstextcheckingresult/regularexpressioncheckingresult(ranges_count_regularexpression_)~bfba22.md) — Creates and returns a type checking result with the specified regular expression data.
- [`regularExpression`](nstextcheckingresult/regularexpression.md) — The regular expression of a type checking result.

### Text Checking Result Components

- [`components`](nstextcheckingresult/components.md) — A dictionary containing the components of a type checking result.

### Text Checking Results for URLs

- [`linkCheckingResult(range:url:)`](nstextcheckingresult/linkcheckingresult(range_url_)~64879d.md) — Creates and returns a text checking result with the specified URL.
- [`url`](nstextcheckingresult/url.md) — The URL of a type checking result.

### Text Checking Results for Addresses

- [`addressCheckingResult(range:components:)`](nstextcheckingresult/addresscheckingresult(range_components_)~819ec9.md) — Creates and returns a text checking result with the specified address components.
- [`addressComponents`](nstextcheckingresult/addresscomponents.md) — The address dictionary of a type checking result.

### Text Checking Results for Transit Information

- [`transitInformationCheckingResult(range:components:)`](nstextcheckingresult/transitinformationcheckingresult(range_components_)~bed0b1.md) — Creates and returns a text checking result with the specified transit information.

### Text Checking Results for Phone Numbers

- [`phoneNumberCheckingResult(range:phoneNumber:)`](nstextcheckingresult/phonenumbercheckingresult(range_phonenumber_)~db9d44.md) — Creates and returns a text checking result with the specified phone number.
- [`phoneNumber`](nstextcheckingresult/phonenumber.md) — The phone number of a type checking result.

### Text Checking Results for Dates and Times

- [`dateCheckingResult(range:date:)`](nstextcheckingresult/datecheckingresult(range_date_)~cae3ae.md) — Creates and returns a text checking result with the specified date.
- [`dateCheckingResult(range:date:timeZone:duration:)`](nstextcheckingresult/datecheckingresult(range_date_timezone_duration_)~ff0b9d.md) — Creates and returns a text checking result with the specified date, time zone, and duration.
- [`date`](nstextcheckingresult/date.md) — The date component of a type checking result.
- [`duration`](nstextcheckingresult/duration.md) — The duration component of a type checking result.
- [`timeZone`](nstextcheckingresult/timezone.md) — The time zone component of a type checking result.

### Text Checking Results for Typography

- [`dashCheckingResult(range:replacementString:)`](nstextcheckingresult/dashcheckingresult(range_replacementstring_)~449b4a.md) — Creates and returns a text checking result with the specified dash corrected replacement string.
- [`quoteCheckingResult(range:replacementString:)`](nstextcheckingresult/quotecheckingresult(range_replacementstring_)~7580dd.md) — Creates and returns a text checking result with the specified quote-balanced replacement string.

### Text Checking Results for Spelling

- [`spellCheckingResult(range:)`](nstextcheckingresult/spellcheckingresult(range_)~7d3138.md) — Creates and returns a text checking result with the range of a misspelled word.
- [`correctionCheckingResult(range:replacementString:)`](nstextcheckingresult/correctioncheckingresult(range_replacementstring_)~fdaba2.md) — Creates and returns a text checking result after detecting a possible correction.

### Text Checking Results for Orthography

- [`orthographyCheckingResult(range:orthography:)`](nstextcheckingresult/orthographycheckingresult(range_orthography_)~d25439.md) — Creates and returns a text checking result with the specified orthography.
- [`orthography`](nstextcheckingresult/orthography.md) — The detected orthography of a type checking result.

### Text Checking Results for Grammar

- [`grammarCheckingResult(range:details:)`](nstextcheckingresult/grammarcheckingresult(range_details_)~b09fd7.md) — Creates and returns a text checking result with the specified array of grammatical errors.
- [`grammarDetails`](nstextcheckingresult/grammardetails.md) — The details of a located grammatical type checking result.

### Adjusting the Ranges of a Text Checking Result

- [`adjustingRanges(offset:)`](nstextcheckingresult/adjustingranges(offset_)~ed4fd4.md) — Returns a new text checking result after adjusting the ranges as specified by the offset.

### Constants

- [Keys for Transit Components](keys-for-transit-components.md) — The following constants identify the possible keys returned in the components dictionary.
- [Keys for Address Components](keys-for-address-components.md) — The following constants identify the possible keys returned in the [`addressComponents`](nstextcheckingresult/addresscomponents.md) dictionary.
- [`NSTextCheckingResult.CheckingType`](nstextcheckingresult/checkingtype.md) — These constants specify the type of checking the methods should do. They are returned by [`resultType`](nstextcheckingresult/resulttype.md).
- [`NSTextCheckingTypes`](nstextcheckingtypes.md) — Defines the types of checking that are available. These values can be combined using the C-bitwise OR operator. The system supports its own internal types, and the user can extend those types by subclassing `NSTextCheckingResult` and add...
- [`NSTextCheckingKey`](nstextcheckingkey.md)
- [Anonymous](1476845-anonymous.md)

### Initializers

- [`init(coder:)`](nstextcheckingresult/init(coder_)~4dd5ba.md)

### Instance Properties

- [`alternativeStrings`](nstextcheckingresult/alternativestrings.md)

### Instance Methods

- [`range(withName:)`](nstextcheckingresult/range(withname_)~f98188.md)

### Type Methods

- [`correctionCheckingResult(range:replacementString:alternativeStrings:)`](nstextcheckingresult/correctioncheckingresult(range_replacementstring_alternativestrings_)~f3c2cc.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Pattern Matching

- [`Scanner`](scanner.md) — A string parser that scans for substrings or characters in a character set, and for numeric values from decimal, hexadecimal, and floating-point representations.
- [`NSRegularExpression`](nsregularexpression.md) — An immutable representation of a compiled regular expression that you apply to Unicode strings.
- [`NSDataDetector`](nsdatadetector.md) — A specialized regular expression object that matches natural language text for predefined data patterns.
- [`NSNotFound`](nsnotfound-4qp9h.md) — A value indicating that a requested item couldn’t be found or doesn’t exist.
