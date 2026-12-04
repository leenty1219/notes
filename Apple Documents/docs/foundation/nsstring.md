---
title: "NSString"
path: /documentation/foundation/nsstring
url: https://developer.apple.com/documentation/foundation/nsstring
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSString

*Class*

A static, plain-text Unicode string object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSString
```

## Mentioned in

- [Implementing Handoff in Your App](implementing-handoff-in-your-app.md)

## Overview

You can use this type in Swift when you need reference semantics or other Foundation-specific behavior.

The [`NSString`](nsstring.md) class and its mutable subclass, [`NSMutableString`](nsmutablestring.md), provide an extensive set of APIs for working with strings, including methods for comparing, searching, and modifying strings. [`NSString`](nsstring.md) objects are used throughout Foundation and other Cocoa frameworks, serving as the basis for all textual and linguistic functionality on the platform.

[`NSString`](nsstring.md) is *toll-free bridged* with its Core Foundation counterpart, [`CFString`](../corefoundation/cfstring.md). See [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2) for more information.

### String Objects

An [`NSString`](nsstring.md) object encodes a Unicode-compliant text string, represented as a sequence of UTF–16 code units. All lengths, character indexes, and ranges are expressed in terms of 16-bit platform-endian values, with index values starting at `0`.

An [`NSString`](nsstring.md) object can be initialized from or written to a C buffer, an [`NSData`](nsdata.md) object, or the contents of an [`NSURL`](nsurl.md). It can also be encoded and decoded to and from ASCII, UTF–8, UTF–16, UTF–32, or any other string encoding represented by [`NSStringEncoding`](nsstringencoding.md).

> **Note**
>
>  An immutable string is a text string that is defined when it is created and subsequently cannot be changed. An immutable string is implemented as an array of UTF–16 code units (in other words, a text string). To create and manage an immutable string, use the [`NSString`](nsstring.md) class. To construct and manage a string that can be changed after it has been created, use [`NSMutableString`](nsmutablestring.md).

The objects you create using [`NSString`](nsstring.md) and [`NSMutableString`](nsmutablestring.md) are referred to as string objects (or, when no confusion will result, merely as strings). The term C string refers to the standard `char *` type.

Because of the nature of class clusters, string objects aren’t actual instances of the [`NSString`](nsstring.md) or [`NSMutableString`](nsmutablestring.md) classes but of one of their private subclasses. Although a string object’s class is private, its interface is public, as declared by these abstract superclasses, [`NSString`](nsstring.md) and [`NSMutableString`](nsmutablestring.md). The string classes adopt the [`NSCopying`](nscopying.md) and [`NSMutableCopying`](nsmutablecopying.md) protocols, making it convenient to convert a string of one type to the other.

#### Understanding Characters

A string object presents itself as a sequence of UTF–16 code units. You can determine how many UTF-16 code units a string object contains with the [`length`](nsstring/length.md) method and can retrieve a specific UTF-16 code unit with the [`character(at:)`](nsstring/character(at_)~f231e8.md) method. These two “primitive” methods provide basic access to a string object.

Most use of strings, however, is at a higher level, with the strings being treated as single entities: You compare strings against one another, search them for substrings, combine them into new strings, and so on. If you need to access string objects character by character, you must understand the Unicode character encoding, specifically issues related to composed character sequences. For details see *The Unicode Standard, Version 4.0* (The Unicode Consortium, Boston: Addison-Wesley, 2003, ISBN 0-321-18578-1) and the Unicode Consortium web site: [http://www.unicode.org/](http://www.unicode.org/). See also [Characters and Grapheme Clusters](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Strings/Articles/stringsClusters.html#//apple_ref/doc/uid/TP40008025) in [String Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Strings/introStrings.html#//apple_ref/doc/uid/10000035i).

Localized string comparisons are based on the Unicode Collation Algorithm, as tailored for different languages by CLDR (Common Locale Data Repository). Both are projects of the Unicode Consortium. Unicode is a registered trademark of Unicode, Inc.

#### Interpreting UTF-16-Encoded Data

When creating an `NSString` object from a UTF-16-encoded string (or a byte stream interpreted as UTF-16), if the byte order is not otherwise specified, `NSString` assumes that the UTF-16 characters are big-endian, unless there is a BOM (byte-order mark), in which case the BOM dictates the byte order. When creating an `NSString` object from an array of `unichar` values, the returned string is always native-endian, since the array always contains UTF–16 code units in native byte order.

### Subclassing Notes

It is possible to subclass [`NSString`](nsstring.md) (and [`NSMutableString`](nsmutablestring.md)), but doing so requires providing storage facilities for the string (which is not inherited by subclasses) and implementing two primitive methods. The abstract [`NSString`](nsstring.md) and [`NSMutableString`](nsmutablestring.md) classes are the public interface of a class cluster consisting mostly of private, concrete classes that create and return a string object appropriate for a given situation. Making your own concrete subclass of this cluster imposes certain requirements (discussed in [Methods to Override](nsstring.md#Methods-to-Override)).

Make sure your reasons for subclassing [`NSString`](nsstring.md) are valid. Instances of your subclass should represent a string and not something else. Thus the only attributes the subclass should have are the length of the character buffer it’s managing and access to individual characters in the buffer. Valid reasons for making a subclass of [`NSString`](nsstring.md) include providing a different backing store (perhaps for better performance) or implementing some aspect of object behavior differently, such as memory management. If your purpose is to add non-essential attributes or metadata to your subclass of [`NSString`](nsstring.md), a better alternative would be object composition (see [Alternatives to Subclassing](nsstring.md#Alternatives-to-Subclassing)). Cocoa already provides an example of this with the [`NSAttributedString`](nsattributedstring.md) class.

#### Methods to Override

Any subclass of `NSString`   *must* override the primitive instance methods [`length`](nsstring/length.md) and [`character(at:)`](nsstring/character(at_)~f231e8.md). These methods must operate on the backing store that you provide for the characters of the string. For this backing store you can use a static array, a dynamically allocated buffer, a standard `NSString` object, or some other data type or mechanism. You may also choose to override, partially or fully, any other `NSString` method for which you want to provide an alternative implementation. For example, for better performance it is recommended that you override [`getCharacters(_:range:)`](nsstring/getcharacters(__range_)~2e67f0.md) and give it a faster implementation.

You might want to implement an initializer for your subclass that is suited to the backing store that the subclass is managing. The `NSString` class does not have a designated initializer, so your initializer need only invoke the [`init()`](../objectivec/nsobject-swift.class/init().md) method of `super`. The `NSString` class adopts the [`NSCopying`](nscopying.md), [`NSMutableCopying`](nsmutablecopying.md), and [`NSCoding`](nscoding.md) protocols; if you want instances of your own custom subclass created from copying or coding, override the methods in these protocols.

#### Alternatives to Subclassing

Often a better and easier alternative to making a subclass of `NSString`—or of any other abstract, public class of a class cluster, for that matter—is object composition. This is especially the case when your intent is to add to the subclass metadata or some other attribute that is not essential to a string object. In object composition, you would have an `NSString` object as one instance variable of your custom class (typically a subclass of `NSObject`) and one or more instance variables that store the metadata that you want for the custom object. Then just design your subclass interface to include accessor methods for the embedded string object and the metadata.

If the behavior you want to add supplements that of the existing class, you could write a category on `NSString`. Keep in mind, however, that this category will be in effect for all instances of `NSString` that you use, and this might have unintended consequences.

## Topics

### Creating and Initializing Strings

- [`init()`](nsstring/init().md) — Returns an initialized `NSString` object that contains no characters.
- [`init(bytes:length:encoding:)`](nsstring/init(bytes_length_encoding_)~431086.md) — Returns an initialized `NSString` object containing a given number of bytes from a given buffer of bytes interpreted in a given encoding.
- [`init(bytesNoCopy:length:encoding:freeWhenDone:)`](nsstring/init(bytesnocopy_length_encoding_freewhendone_)~ad177c.md) — Returns an initialized `NSString` object that contains a given number of bytes from a given buffer of bytes interpreted in a given encoding, and optionally frees the buffer.
- [`init(characters:length:)`](nsstring/init(characters_length_)~c3505b.md) — Returns an initialized `NSString` object that contains a given number of characters from a given C array of UTF-16 code units.
- [`init(charactersNoCopy:length:freeWhenDone:)`](nsstring/init(charactersnocopy_length_freewhendone_)~2f9ae7.md) — Returns an initialized `NSString` object that contains a given number of characters from a given C array of UTF-16 code units.
- [`init(string:)`](nsstring/init(string_)-210xa~61a32c.md) — Returns an `NSString` object initialized by copying the characters from another given string.
- [`init(format:arguments:)`](nsstring/init(format_arguments_)~4e9e4b.md) — Returns an `NSString` object initialized by using a given format string as a template into which the remaining argument values are substituted without any localization.
- [`init(format:locale:arguments:)`](nsstring/init(format_locale_arguments_)~700877.md) — Returns an `NSString` object initialized by using a given format string as a template into which the remaining argument values are substituted according to given locale information. This method is meant to be called from within a variadi...
- [`init(data:encoding:)`](nsstring/init(data_encoding_)~cec5e1.md) — Returns an `NSString` object initialized by converting given data into UTF-16 code units using a given encoding.
- [`localizedUserNotificationString(forKey:arguments:)`](nsstring/localizedusernotificationstring(forkey_arguments_)~611a7d.md) — Returns a localized string intended for display in a notification alert.
- [`localizedStringWithFormat(_:_:)`](nsstring/localizedstringwithformat(____)~6e251a.md)
- [`unichar`](unichar.md) — Type for UTF-16 code units.

### Creating and Initializing a String from a File

- [`init(contentsOfFile:encoding:)`](nsstring/init(contentsoffile_encoding_)~ab240c.md) — Returns an `NSString` object initialized by reading data from the file at a given path using a given encoding.
- [`init(contentsOfFile:usedEncoding:)`](nsstring/init(contentsoffile_usedencoding_)~6e9ca0.md) — Returns an `NSString` object initialized by reading data from the file at a given path and returns by reference the encoding used to interpret the characters.

### Getting a String’s Length

- [`length`](nsstring/length.md) — The number of UTF-16 code units in the receiver.
- [`lengthOfBytes(using:)`](nsstring/lengthofbytes(using_)~fc7762.md) — Returns the number of bytes required to store the receiver in a given encoding.
- [`maximumLengthOfBytes(using:)`](nsstring/maximumlengthofbytes(using_)~edb80a.md) — Returns the maximum number of bytes needed to store the receiver in a given encoding.

### Getting Characters and Bytes

- [`character(at:)`](nsstring/character(at_)~f231e8.md) — Returns the character at a given UTF-16 code unit index.
- [`getCharacters(_:range:)`](nsstring/getcharacters(__range_)~2e67f0.md) — Copies characters from a given range in the receiver into a given buffer.
- [`getBytes(_:maxLength:usedLength:encoding:options:range:remaining:)`](nsstring/getbytes(__maxlength_usedlength_encoding_options_range_remaining_)~86e717.md) — Gets a given range of characters as bytes in a specified encoding.

### Getting C Strings

- [`cString(using:)`](nsstring/cstring(using_)~bb308b.md) — Returns a representation of the string as a C string using a given encoding.
- [`getCString(_:maxLength:encoding:)`](nsstring/getcstring(__maxlength_encoding_)~40be1a.md) — Converts the string to a given encoding and stores it in a buffer.
- [`utf8String`](nsstring/utf8string.md) — A null-terminated UTF8 representation of the string.

### Identifying and Comparing Strings

- [`caseInsensitiveCompare(_:)`](nsstring/caseinsensitivecompare(__)~2b8a27.md) — Returns the result of invoking [`compare(_:options:)`](nsstring/compare(__options_)~ddd727.md) with `NSCaseInsensitiveSearch` as the only option.
- [`localizedCaseInsensitiveCompare(_:)`](nsstring/localizedcaseinsensitivecompare(__)~642fb4.md) — Compares the string with a given string using a case-insensitive, localized, comparison.
- [`compare(_:)`](nsstring/compare(__)~fdc881.md) — Returns the result of invoking [`compare(_:options:range:)`](nsstring/compare(__options_range_)~93a0eb.md) with no options and the receiver’s full extent as the range.
- [`localizedCompare(_:)`](nsstring/localizedcompare(__)~e6986f.md) — Compares the string and a given string using a localized comparison.
- [`compare(_:options:)`](nsstring/compare(__options_)~ddd727.md) — Compares the string with the specified string using the given options.
- [`compare(_:options:range:)`](nsstring/compare(__options_range_)~93a0eb.md) — Returns the result of invoking [`compare(_:options:range:locale:)`](nsstring/compare(__options_range_locale_)~997cb3.md) with a `nil` locale.
- [`compare(_:options:range:locale:)`](nsstring/compare(__options_range_locale_)~997cb3.md) — Compares the string using the specified options and returns the lexical ordering for the range.
- [`localizedStandardCompare(_:)`](nsstring/localizedstandardcompare(__)~64c562.md) — Compares strings as sorted by the Finder.
- [`hasPrefix(_:)`](nsstring/hasprefix(__)~3fc943.md) — Returns a Boolean value that indicates whether a given string matches the beginning characters of the receiver.
- [`hasSuffix(_:)`](nsstring/hassuffix(__)~e33ba2.md) — Returns a Boolean value that indicates whether a given string matches the ending characters of the receiver.
- [`isEqual(to:)`](nsstring/isequal(to_)~36f94a.md) — Returns a Boolean value that indicates whether a given string is equal to the receiver using a literal Unicode-based comparison.
- [`hash`](nsstring/hash.md) — An unsigned integer that can be used as a hash table address.
- [`NSString.CompareOptions`](nsstring/compareoptions.md) — These values represent the options available to many of the string classes’ search and comparison methods.
- [`NSString.EncodingConversionOptions`](nsstring/encodingconversionoptions.md) — Options for converting string encodings.

### Combining Strings

- [`appendingFormat(_:_:)`](nsstring/appendingformat(____)~baffbc.md)
- [`appending(_:)`](nsstring/appending(__)~80bd31.md) — Returns a new string made by appending a given string to the receiver.
- [`padding(toLength:withPad:startingAt:)`](nsstring/padding(tolength_withpad_startingat_)~8ec776.md) — Returns a new string formed from the receiver by either removing characters from the end, or by appending as many occurrences as necessary of a given pad string.

### Changing Case

- [`lowercased`](nsstring/lowercased.md) — A lowercase representation of the string.
- [`localizedLowercase`](nsstring/localizedlowercase.md) — Returns a version of the string with all letters converted to lowercase, taking into account the current locale.
- [`lowercased(with:)`](nsstring/lowercased(with_)~bd4f26.md) — Returns a version of the string with all letters converted to lowercase, taking into account the specified locale.
- [`uppercased`](nsstring/uppercased.md) — An uppercase representation of the string.
- [`localizedUppercase`](nsstring/localizeduppercase.md) — Returns a version of the string with all letters converted to uppercase, taking into account the current locale.
- [`uppercased(with:)`](nsstring/uppercased(with_)~8bfb66.md) — Returns a version of the string with all letters converted to uppercase, taking into account the specified locale.
- [`capitalized`](nsstring/capitalized.md) — A capitalized representation of the string.
- [`localizedCapitalized`](nsstring/localizedcapitalized.md) — Returns a capitalized representation of the receiver using the current locale.
- [`capitalized(with:)`](nsstring/capitalized(with_)~62e727.md) — Returns a capitalized representation of the receiver using the specified locale.

### Dividing Strings

- [`components(separatedBy:)`](nsstring/components(separatedby_)-238fy~586ca6.md) — Returns an array containing substrings from the receiver that have been divided by a given separator.
- [`components(separatedBy:)`](nsstring/components(separatedby_)-27x9g~d69304.md) — Returns an array containing substrings from the receiver that have been divided by characters in a given set.
- [`trimmingCharacters(in:)`](nsstring/trimmingcharacters(in_)~071af4.md) — Returns a new string made by removing from both ends of the receiver characters contained in a given character set.
- [`substring(from:)`](nsstring/substring(from_)~dc0d8a.md) — Returns a new string containing the characters of the receiver from the one at a given index to the end.
- [`substring(with:)`](nsstring/substring(with_)~f2ef37.md) — Returns a string object containing the characters of the receiver that lie within a given range.
- [`substring(to:)`](nsstring/substring(to_)~13203e.md) — Returns a new string containing the characters of the receiver up to, but not including, the one at a given index.

### Normalizing Strings

- [`decomposedStringWithCanonicalMapping`](nsstring/decomposedstringwithcanonicalmapping.md) — A string made by normalizing the string’s contents using the Unicode Normalization Form D.
- [`decomposedStringWithCompatibilityMapping`](nsstring/decomposedstringwithcompatibilitymapping.md) — A string made by normalizing the receiver’s contents using the Unicode Normalization Form KD.
- [`precomposedStringWithCanonicalMapping`](nsstring/precomposedstringwithcanonicalmapping.md) — A string made by normalizing the string’s contents using the Unicode Normalization Form C.
- [`precomposedStringWithCompatibilityMapping`](nsstring/precomposedstringwithcompatibilitymapping.md) — A string made by normalizing the receiver’s contents using the Unicode Normalization Form KC.

### Folding Strings

- [`folding(options:locale:)`](nsstring/folding(options_locale_)~e91865.md) — Creates a string suitable for comparison by removing the specified character distinctions from a string.

### Transforming Strings

- [`applyingTransform(_:reverse:)`](nsstring/applyingtransform(__reverse_)~13a955.md) — Returns a new string by applying a specified transform to the string.
- [`StringTransform`](stringtransform.md) — Constants representing an ICU string transform.

### Finding Characters and Substrings

- [`contains(_:)`](nsstring/contains(__)~6f3567.md) — Returns a Boolean value indicating whether the string contains a given string by performing a case-sensitive, locale-unaware search.
- [`localizedCaseInsensitiveContains(_:)`](nsstring/localizedcaseinsensitivecontains(__)~e155f9.md) — Returns a Boolean value indicating whether the string contains a given string by performing a case-insensitive, locale-aware search.
- [`localizedStandardContains(_:)`](nsstring/localizedstandardcontains(__)~d8ab78.md) — Returns a Boolean value indicating whether the string contains a given string by performing a case and diacritic insensitive, locale-aware search.
- [`rangeOfCharacter(from:)`](nsstring/rangeofcharacter(from_)~67d40b.md) — Finds and returns the range in the string of the first character from a given character set.
- [`rangeOfCharacter(from:options:)`](nsstring/rangeofcharacter(from_options_)~e04a1d.md) — Finds and returns the range in the string of the first character, using given options, from a given character set.
- [`rangeOfCharacter(from:options:range:)`](nsstring/rangeofcharacter(from_options_range_)~50efd4.md) — Finds and returns the range in the string of the first character from a given character set found in a given range with given options.
- [`range(of:)`](nsstring/range(of_)~b7c5c8.md) — Finds and returns the range of the first occurrence of a given string within the string.
- [`range(of:options:)`](nsstring/range(of_options_)~ac209f.md) — Finds and returns the range of the first occurrence of a given string within the string, subject to given options.
- [`range(of:options:range:)`](nsstring/range(of_options_range_)~b2c0cc.md) — Finds and returns the range of the first occurrence of a given string, within the given range of the string, subject to given options.
- [`range(of:options:range:locale:)`](nsstring/range(of_options_range_locale_)~b57cef.md) — Finds and returns the range of the first occurrence of a given string within a given range of the string, subject to given options, using the specified locale, if any.
- [`localizedStandardRange(of:)`](nsstring/localizedstandardrange(of_)~3ddc0a.md) — Finds and returns the range of the first occurrence of a given string within the string by performing a case and diacritic insensitive, locale-aware search.
- [`enumerateLines(_:)`](nsstring/enumeratelines(__)~460a36.md) — Enumerates all the lines in the string.
- [`enumerateSubstrings(in:options:using:)`](nsstring/enumeratesubstrings(in_options_using_)~bd4dda.md) — Enumerates the substrings of the specified type in the specified range of the string.

### Replacing Substrings

- [`replacingOccurrences(of:with:)`](nsstring/replacingoccurrences(of_with_)~a13fde.md) — Returns a new string in which all occurrences of a target string in the receiver are replaced by another given string.
- [`replacingOccurrences(of:with:options:range:)`](nsstring/replacingoccurrences(of_with_options_range_)~db161c.md) — Returns a new string in which all occurrences of a target string in a specified range of the receiver are replaced by another given string.
- [`replacingCharacters(in:with:)`](nsstring/replacingcharacters(in_with_)~14d1d7.md) — Returns a new string in which the characters in a specified range of the receiver are replaced by a given string.

### Getting a Shared Prefix

- [`commonPrefix(with:options:)`](nsstring/commonprefix(with_options_)~b6ada9.md) — Returns a string containing characters the receiver and a given string have in common, starting from the beginning of each up to the first characters that aren’t equivalent.

### Performing Linguistic Analysis

- [`enumerateLinguisticTags(in:scheme:options:orthography:using:)`](nsstring/enumeratelinguistictags(in_scheme_options_orthography_using_)~7904f7.md) — Performs linguistic analysis on the specified string by enumerating the specific range of the string, providing the Block with the located tags. *(deprecated)*
- [`linguisticTags(in:scheme:options:orthography:tokenRanges:)`](nsstring/linguistictags(in_scheme_options_orthography_tokenranges_)~640374.md) — Returns an array of linguistic tags for the specified range and requested tags within the receiving string. *(deprecated)*
- [`NSString.EnumerationOptions`](nsstring/enumerationoptions.md) — Constants to specify kinds of substrings and styles of enumeration.

### Determining Line and Paragraph Ranges

- [`getLineStart(_:end:contentsEnd:for:)`](nsstring/getlinestart(__end_contentsend_for_)~ca0924.md) — Returns by reference the beginning of the first line and the end of the last line touched by the given range.
- [`lineRange(for:)`](nsstring/linerange(for_)~cd3a8e.md) — Returns the range of characters representing the line or lines containing a given range.
- [`getParagraphStart(_:end:contentsEnd:for:)`](nsstring/getparagraphstart(__end_contentsend_for_)~c1d418.md) — Returns by reference the beginning of the first paragraph and the end of the last paragraph touched by the given range.
- [`paragraphRange(for:)`](nsstring/paragraphrange(for_)~e232dd.md) — Returns the range of characters representing the paragraph or paragraphs containing a given range.

### Determining Composed Character Sequences

- [`rangeOfComposedCharacterSequence(at:)`](nsstring/rangeofcomposedcharactersequence(at_)~991c78.md) — Returns the range in the receiver of the composed character sequence located at a given index.
- [`rangeOfComposedCharacterSequences(for:)`](nsstring/rangeofcomposedcharactersequences(for_)~4a55a2.md) — Returns the range in the string of the composed character sequences for a given range.

### Writing to a File or URL

- [`write(toFile:atomically:encoding:)`](nsstring/write(tofile_atomically_encoding_)~dcc3ac.md) — Writes the contents of the receiver to a file at a given path using a given encoding.
- [`write(to:atomically:encoding:)`](nsstring/write(to_atomically_encoding_)~056e10.md) — Writes the contents of the receiver to the URL specified by `url` using the specified encoding.

### Converting String Contents Into a Property List

- [`propertyList()`](nsstring/propertylist().md) — Parses the receiver as a text representation of a property list, returning an `NSString`, `NSData`, `NSArray`, or `NSDictionary` object, according to the topmost element.
- [`propertyListFromStringsFileFormat()`](nsstring/propertylistfromstringsfileformat().md) — Returns a dictionary object initialized with the keys and values found in the receiver.

### Sizing and Drawing Strings

- [`draw(at:withAttributes:)`](nsstring/draw(at_withattributes_)~0986b9.md) — Draws the receiver with the font and other display characteristics of the given attributes, at the specified point in the current graphics context.
- [`draw(in:withAttributes:)`](nsstring/draw(in_withattributes_)~1932ae.md) — Draws the attributed string inside the specified bounding rectangle.
- [`draw(with:options:attributes:context:)`](nsstring/draw(with_options_attributes_context_)~2bab3c.md) — Draws the attributed string in the specified bounding rectangle using the provided options.
- [`boundingRect(with:options:attributes:context:)`](nsstring/boundingrect(with_options_attributes_context_)~fc4c1d.md) — Calculates and returns the bounding rect for the receiver drawn using the given options and display characteristics, within the specified rectangle in the current graphics context.
- [`size(withAttributes:)`](nsstring/size(withattributes_)~6b8fe8.md) — Returns the bounding box size the receiver occupies when drawn with the given attributes.
- [`variantFittingPresentationWidth(_:)`](nsstring/variantfittingpresentationwidth(__)~97ad37.md) — Returns a string variation suitable for the specified presentation width.
- [`NSStringDrawingOptions`](../uikit/nsstringdrawingoptions.md) — Constants that specify the rendering options for drawing a string.

### Getting Numeric Values

- [`doubleValue`](nsstring/doublevalue.md) — The floating-point value of the string as a `double`.
- [`floatValue`](nsstring/floatvalue.md) — The floating-point value of the string as a `float`.
- [`intValue`](nsstring/intvalue.md) — The integer value of the string.
- [`integerValue`](nsstring/integervalue.md) — The `NSInteger` value of the string.
- [`longLongValue`](nsstring/longlongvalue.md) — The `long long` value of the string.
- [`boolValue`](nsstring/boolvalue.md) — The Boolean value of the string.

### Working with Encodings

- [`availableStringEncodings`](nsstring/availablestringencodings.md) — Returns a zero-terminated list of the encodings string objects support in the application’s environment.
- [`defaultCStringEncoding`](nsstring/defaultcstringencoding.md) — Returns the C-string encoding assumed for any method accepting a C string as an argument.
- [`stringEncoding(for:encodingOptions:convertedString:usedLossyConversion:)`](nsstring/stringencoding(for_encodingoptions_convertedstring_usedlossyconversion_)~7658c6.md) — Returns the string encoding for the given data as detected by attempting to create a string according to the specified encoding options.
- [`localizedName(of:)`](nsstring/localizedname(of_)~be5e7a.md) — Returns a human-readable string giving the name of a given encoding.
- [`canBeConverted(to:)`](nsstring/canbeconverted(to_)~0a3eff.md) — Returns a Boolean value that indicates whether the receiver can be converted to a given encoding without loss of information.
- [`data(using:)`](nsstring/data(using_)~5bccfb.md) — Returns an `NSData` object containing a representation of the receiver encoded using a given encoding.
- [`data(using:allowLossyConversion:)`](nsstring/data(using_allowlossyconversion_)~5198f9.md) — Returns an `NSData` object containing a representation of the receiver encoded using a given encoding.
- [`description`](nsstring/description.md)
- [`fastestEncoding`](nsstring/fastestencoding.md) — The fastest encoding to which the receiver may be converted without loss of information.
- [`smallestEncoding`](nsstring/smallestencoding.md) — The smallest encoding to which the receiver can be converted without loss of information.
- [`StringEncodingDetectionOptionsKey`](stringencodingdetectionoptionskey.md)
- [NSString Handling Exception Names](nsstring-handling-exception-names.md) — These constants define the names of exceptions raised if `NSString` cannot represent a string in a given encoding, or parse a string as a property list.

### Working with Paths

- [`path(withComponents:)`](nsstring/path(withcomponents_)~d61045.md) — Returns a string built from the strings in a given array by concatenating them with a path separator between each pair.
- [`pathComponents`](nsstring/pathcomponents.md) — The file-system path components of the receiver.
- [`completePath(into:caseSensitive:matchesInto:filterTypes:)`](nsstring/completepath(into_casesensitive_matchesinto_filtertypes_)~21bf9c.md) — Interprets the receiver as a path in the file system and attempts to perform filename completion, returning a numeric value that indicates whether a match was possible, and by reference the longest path that matches the receiver.
- [`fileSystemRepresentation`](nsstring/filesystemrepresentation.md) — A file system-specific representation of the receiver.
- [`getFileSystemRepresentation(_:maxLength:)`](nsstring/getfilesystemrepresentation(__maxlength_)~d7197a.md) — Interprets the receiver as a system-independent path and fills a buffer with a C-string in a format and encoding suitable for use with file-system calls.
- [`isAbsolutePath`](nsstring/isabsolutepath.md) — A Boolean value that indicates whether the receiver represents an absolute path.
- [`lastPathComponent`](nsstring/lastpathcomponent.md) — The last path component of the receiver.
- [`pathExtension`](nsstring/pathextension.md) — The path extension, if any, of the string as interpreted as a path.
- [`abbreviatingWithTildeInPath`](nsstring/abbreviatingwithtildeinpath.md) — A new string that replaces the current home directory portion of the current path with a tilde (`~`) character.
- [`appendingPathComponent(_:)`](nsstring/appendingpathcomponent(__)~5c3c5e.md) — Returns a new string made by appending to the receiver a given string.
- [`appendingPathExtension(_:)`](nsstring/appendingpathextension(__)~b0cea5.md) — Returns a new string made by appending to the receiver an extension separator followed by a given extension.
- [`deletingLastPathComponent`](nsstring/deletinglastpathcomponent.md) — A new string made by deleting the last path component from the receiver, along with any final path separator.
- [`deletingPathExtension`](nsstring/deletingpathextension.md) — A new string made by deleting the extension (if any, and only the last) from the receiver.
- [`expandingTildeInPath`](nsstring/expandingtildeinpath.md) — A new string made by expanding the initial component of the receiver to its full path value.
- [`resolvingSymlinksInPath`](nsstring/resolvingsymlinksinpath.md) — A new string made from the receiver by resolving all symbolic links and standardizing path.
- [`standardizingPath`](nsstring/standardizingpath.md) — A new string made by removing extraneous path components from the receiver.
- [`strings(byAppendingPaths:)`](nsstring/strings(byappendingpaths_)~1f5268.md) — Returns an array of strings made by separately appending to the receiver each string in a given array.

### Working with URL Strings

- [`addingPercentEncoding(withAllowedCharacters:)`](nsstring/addingpercentencoding(withallowedcharacters_)~7da568.md) — Returns a new string made from the receiver by replacing all characters not in the specified set with percent-encoded characters.
- [`removingPercentEncoding`](nsstring/removingpercentencoding.md) — Returns a new string made from the receiver by replacing all percent encoded sequences with the matching UTF-8 characters.

### Deprecated

- [`string(withCString:)`](nsstring/string(withcstring_)~09691f.md) — Creates a new string using a given C-string. *(deprecated)*
- [`init(CString:)`](nsstring/init(cstring_)-vkuo~f5cbf5.md) — Initializes the receiver, a newly allocated `NSString` object, by converting the data in a given C-string from the default C-string encoding into the Unicode character encoding. *(deprecated)*
- [`string(withCString:length:)`](nsstring/string(withcstring_length_)~cab81e.md) — Returns a string containing the characters in a given C-string. *(deprecated)*
- [`init(CString:length:)`](nsstring/init(cstring_length_)-5ure3~142561.md) — Initializes the receiver, a newly allocated `NSString` object, by converting the data in a given C-string from the default C-string encoding into the Unicode character encoding. *(deprecated)*
- [`init(CStringNoCopy:length:freeWhenDone:)`](nsstring/init(cstringnocopy_length_freewhendone_)-86dm2~5d049a.md) — Initializes the receiver, a newly allocated `NSString` object, by converting the data in a given C-string from the default C-string encoding into the Unicode character encoding. *(deprecated)*
- [`string(withContentsOfFile:)`](nsstring/string(withcontentsoffile_)~aee898.md) — Returns a string created by reading data from the file named by a given path. *(deprecated)*
- [`init(contentsOfFile:)`](nsstring/init(contentsoffile_)~e5815b.md) — Initializes the receiver, a newly allocated `NSString` object, by reading data from the file named by `path`. *(deprecated)*
- [`string(withContentsOf:)`](nsstring/string(withcontentsof_)~ac1928.md) — Returns a string created by reading data from the file named by a given URL. *(deprecated)*
- [`init(contentsOfURL:)`](nsstring/init(contentsofurl_)~9663fe.md) — Initializes the receiver, a newly allocated `NSString` object, by reading data from the location named by a given URL. *(deprecated)*
- [`write(toFile:atomically:)`](nsstring/write(tofile_atomically_)~b6f42a.md) — Writes the contents of the receiver to the file specified by a given path. *(deprecated)*
- [`write(to:atomically:)`](nsstring/write(to_atomically_)~8021e2.md) — Writes the contents of the receiver to the location specified by a given URL. *(deprecated)*
- [`getCharacters(_:)`](nsstring/getcharacters(__)~172357.md) — Copies all characters from the receiver into a given buffer. *(deprecated)*
- [`cString()`](nsstring/cstring().md) — Returns a representation of the receiver as a C string in the default C-string encoding. *(deprecated)*
- [`lossyCString()`](nsstring/lossycstring().md) — Returns a representation of the receiver as a C string in the default C-string encoding, possibly losing information in converting to that encoding. *(deprecated)*
- [`cStringLength()`](nsstring/cstringlength().md) — Returns the length in char-sized units of the receiver’s C-string representation in the default C-string encoding. *(deprecated)*
- [`getCString(_:)`](nsstring/getcstring(__)~e121d4.md) — Invokes [`getCString(_:maxLength:range:remaining:)`](nsstring/getcstring(__maxlength_range_remaining_)~31c2ca.md) with `NSMaximumStringLength` as the maximum length, the receiver’s entire extent as the range, and `NULL` for the remaining... *(deprecated)*
- [`getCString(_:maxLength:)`](nsstring/getcstring(__maxlength_)~161127.md) — Invokes [`getCString(_:maxLength:range:remaining:)`](nsstring/getcstring(__maxlength_range_remaining_)~31c2ca.md) with `maxLength` as the maximum length in char-sized units, the receiver’s entire extent as the range, and `NULL` for the r... *(deprecated)*
- [`getCString(_:maxLength:range:remaining:)`](nsstring/getcstring(__maxlength_range_remaining_)~31c2ca.md) — Converts the receiver’s content to the default C-string encoding and stores them in a given buffer. *(deprecated)*
- [`addingPercentEscapes(using:)`](nsstring/addingpercentescapes(using_)~388162.md) — Returns a representation of the receiver using a given encoding to determine the percent escapes necessary to convert the receiver into a legal URL string. *(deprecated)*
- [`replacingPercentEscapes(using:)`](nsstring/replacingpercentescapes(using_)~b85208.md) — Returns a new string made by replacing in the receiver all percent escapes with the matching characters as determined by a given encoding. *(deprecated)*
- [`draw(with:options:attributes:)`](nsstring/draw(with_options_attributes_)~ff8dc6.md) — Draws the receiver with the specified options and other display characteristics of the given attributes, within the specified rectangle in the current graphics context. *(deprecated)*
- [`boundingRect(with:options:attributes:)`](nsstring/boundingrect(with_options_attributes_)~8b6d35.md) — Calculates and returns the bounding rect for the receiver drawn using the given options and display characteristics, within the specified rectangle in the current graphics context. *(deprecated)*

### Structures

- [`NSString.DrawingOptions`](nsstring/drawingoptions.md)

### Initializers

- [`init(bytesNoCopy:length:encoding:deallocator:)`](nsstring/init(bytesnocopy_length_encoding_deallocator_)~89e2a5.md)
- [`init(cString:)`](nsstring/init(cstring_)-5mpk8~bf8f5b.md) *(deprecated)*
- [`init(cString:encoding:)`](nsstring/init(cstring_encoding_)-20f9h~195bfe.md) — Returns an @c NSString object initialized using the characters in a given C array, interpreted according to a given encoding.
- [`init(cString:length:)`](nsstring/init(cstring_length_)-4bbpi~0cf342.md) *(deprecated)*
- [`init(cStringNoCopy:length:freeWhenDone:)`](nsstring/init(cstringnocopy_length_freewhendone_)-7ssxw~22b3e7.md) *(deprecated)*
- [`init(charactersNoCopy:length:deallocator:)`](nsstring/init(charactersnocopy_length_deallocator_)~cec90d.md)
- [`init(coder:)`](nsstring/init(coder_)~4dd5ba.md)
- [`init(contentsOf:)`](nsstring/init(contentsof_)~d53f41.md) — Returns an @c NSString object initialized by reading data from the URL named by @c url. *(deprecated)*
- [`init(contentsOf:encoding:)`](nsstring/init(contentsof_encoding_)~289301.md) — Returns an @c NSString object initialized by reading data from a given URL interpreted using a given encoding.
- [`init(contentsOf:usedEncoding:)`](nsstring/init(contentsof_usedencoding_)~592489.md) — Returns an @c NSString object initialized by reading data from a given URL and returns by reference the encoding used to interpret the data.
- [`init(format:_:)`](nsstring/init(format___)~6afb4e.md)
- [`init(format:locale:_:)`](nsstring/init(format_locale___)~eb9a19.md)
- [`init(string:)`](nsstring/init(string_)-7xgq7~c142b2.md) — Returns an `NSString` object initialized by copying the characters from another given string.
- [`init(utf8String:)`](nsstring/init(utf8string_)-vg2b~3b84ab.md) — Returns an @c NSString object initialized by copying the characters from a given C array of UTF8-encoded bytes.

### Instance Properties

- [`customPlaygroundQuickLook`](nsstring/customplaygroundquicklook.md) — A custom playground Quick Look for this instance. *(deprecated)*

### Instance Methods

- [`appendingPathComponent(_:conformingTo:)`](nsstring/appendingpathcomponent(__conformingto_)~2a0848.md)
- [`appendingPathExtension(for:)`](nsstring/appendingpathextension(for_)~a441a7.md)
- [`sr_sensorForDeletionRecordsFromSensor()`](nsstring/sr_sensorfordeletionrecordsfromsensor().md) *(deprecated)*

### Type Methods

- [`deferredLocalizedIntentsString(with:_:)`](nsstring/deferredlocalizedintentsstring(with___)~9e65c3.md)
- [`deferredLocalizedIntentsString(with:table:_:)`](nsstring/deferredlocalizedintentsstring(with_table___)~635c8e.md)
- [`deferredLocalizedIntentsString(with:table:arguments:)`](nsstring/deferredlocalizedintentsstring(with_table_arguments_)~d013e9.md)

### Default Implementations

- [ExpressibleByStringLiteral Implementations](nsstring/expressiblebystringliteral-implementations.md)
- [NSString Implementations](nsstring/nsstring-implementations.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NSMutableString`](nsmutablestring.md) — A dynamic plain-text Unicode string object.

### Conforms To

- [`CKRecordValue`](../cloudkit/ckrecordvalue-c.protocol.md) — The protocol that provides strong type-checking for objects that the CloudKit framework stores on the server.
- [`CKRecordValueProtocol`](../cloudkit/ckrecordvalueprotocol.md) — A description of a CloudKit record value.
- [`CNKeyDescriptor`](../contacts/cnkeydescriptor.md) — This protocol is reserved for Contacts framework usage.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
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
- [`NSPasteboardReading`](../appkit/nspasteboardreading.md) — A set of methods that defines the interface for initializing an object from a pasteboard.
- [`NSPasteboardWriting`](../appkit/nspasteboardwriting.md) — A set of methods that defines the interface for retrieving a representation of an object that can be written to a pasteboard.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
