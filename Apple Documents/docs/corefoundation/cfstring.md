---
title: "CFString"
path: /documentation/corefoundation/cfstring
url: https://developer.apple.com/documentation/corefoundation/cfstring
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFString

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFString
```

## Overview

CFString provides a suite of efficient string-manipulation and string-conversion functions. It offers seamless Unicode support and facilitates the sharing of data between Cocoa and C-based programs. CFString objects are immutable—use [`CFMutableString`](cfmutablestring.md) to create and manage a string that can be changed after it has been created.

CFString has two primitive functions, [`CFStringGetLength(_:)`](cfstringgetlength(__)~9c290b.md) and [`CFStringGetCharacterAtIndex(_:_:)`](cfstringgetcharacteratindex(____)~c46229.md), that provide the basis for all other functions in its interface. The `CFStringGetLength` function returns the total number (in terms of UTF-16 code pairs) of characters in the string. The `CFStringGetCharacterAtIndex` function gives access to each character in the string by index, with index values starting at `0`.

CFString provides functions for finding and comparing strings. It also provides functions for reading numeric values from strings, for combining strings in various ways, and for converting a string to different forms (such as encoding and case changes). A number of functions, for example `CFStringFindWithOptions`, allow you to specify a range over which to operate within a string. The specified range must not exceed the length of the string. Debugging options may help you to catch any errors that arise if a range does exceed a string’s length.

Like other Core Foundation types, you can hash CFStrings using the [`CFHash(_:)`](cfhash(__)~1e7c76.md) function. You should never, though, store a hash value outside of your application and expect it to be useful if you read it back in later (hash values may change between different releases of the operating system).

CFString is “toll-free bridged” with its Cocoa Foundation counterpart, [`NSString`](../foundation/nsstring.md). This means that the Core Foundation type is interchangeable in function or method calls with the bridged Foundation object. Therefore, in a method where you see an `NSString *` parameter, you can pass in a `CFStringRef`, and in a function where you see a `CFStringRef` parameter, you can pass in an NSString instance. This also applies to concrete subclasses of NSString. See [Toll-Free Bridged Types](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFDesignConcepts/Articles/tollFreeBridgedTypes.html#//apple_ref/doc/uid/TP40010677) for more information on toll-free bridging.

## Topics

### Creating a CFString

- [`CFStringCreateArrayBySeparatingStrings(_:_:_:)`](cfstringcreatearraybyseparatingstrings(______)~741ee9.md) — Creates an array of CFString objects from a single CFString object.
- [`CFStringCreateByCombiningStrings(_:_:_:)`](cfstringcreatebycombiningstrings(______)~4ead53.md) — Creates a single string from the individual CFString objects that comprise the elements of an array.
- [`CFStringCreateCopy(_:_:)`](cfstringcreatecopy(____)~096113.md) — Creates an immutable copy of a string.
- [`CFStringCreateFromExternalRepresentation(_:_:_:)`](cfstringcreatefromexternalrepresentation(______)~364185.md) — Creates a string from its “external representation.”
- [`CFStringCreateWithBytes(_:_:_:_:_:)`](cfstringcreatewithbytes(__________)~bbb9e5.md) — Creates a string from a buffer containing characters in a specified encoding.
- [`CFStringCreateWithBytesNoCopy(_:_:_:_:_:_:)`](cfstringcreatewithbytesnocopy(____________)~04af8e.md) — Creates a string from a buffer, containing characters in a specified encoding, that might serve as the backing store for the new string.
- [`CFStringCreateWithCharacters(_:_:_:)`](cfstringcreatewithcharacters(______)~32a265.md) — Creates a string from a buffer of Unicode characters.
- [`CFStringCreateWithCharactersNoCopy(_:_:_:_:)`](cfstringcreatewithcharactersnocopy(________)~abc7e2.md) — Creates a string from a buffer of Unicode characters that might serve as the backing store for the object.
- [`CFStringCreateWithCString(_:_:_:)`](cfstringcreatewithcstring(______)~af9e6d.md) — Creates an immutable string from a C string.
- [`CFStringCreateWithCStringNoCopy(_:_:_:_:)`](cfstringcreatewithcstringnocopy(________)~5f69ad.md) — Creates a CFString object from an external C string buffer that might serve as the backing store for the object.
- [`CFStringCreateWithFormatAndArguments(_:_:_:_:)`](cfstringcreatewithformatandarguments(________)~757fe5.md) — Creates an immutable string from a formatted string and a variable number of arguments (specified in a parameter of type `va_list`).
- [`CFStringCreateWithPascalString(_:_:_:)`](cfstringcreatewithpascalstring(______)~461f19.md) — Creates an immutable CFString object from a Pascal string.
- [`CFStringCreateWithPascalStringNoCopy(_:_:_:_:)`](cfstringcreatewithpascalstringnocopy(________)~1573da.md) — Creates a CFString object from an external Pascal string buffer that might serve as the backing store for the object.
- [`CFStringCreateWithSubstring(_:_:_:)`](cfstringcreatewithsubstring(______)~5c7ca0.md) — Creates an immutable string from a segment (substring) of an existing string.

### Searching Strings

- [`CFStringCreateArrayWithFindResults(_:_:_:_:_:)`](cfstringcreatearraywithfindresults(__________)~b73422.md) — Searches a string for multiple occurrences of a substring and creates an array of ranges identifying the locations of these substrings within the target string.
- [`CFStringFind(_:_:_:)`](cfstringfind(______)~6e58ed.md) — Searches for a substring within a string and, if it is found, yields the range of the substring within the object’s characters.
- [`CFStringFindCharacterFromSet(_:_:_:_:_:)`](cfstringfindcharacterfromset(__________)~2c4499.md) — Query the range of the first character contained in the specified character set.
- [`CFStringFindWithOptions(_:_:_:_:_:)`](cfstringfindwithoptions(__________)~8d4193.md) — Searches for a substring within a range of the characters represented by a string and, if the substring is found, returns its range within the object’s characters.
- [`CFStringFindWithOptionsAndLocale(_:_:_:_:_:_:)`](cfstringfindwithoptionsandlocale(____________)~0cccca.md) — Returns a Boolean value that indicates whether a given string was found in a given source string.
- [`CFStringGetLineBounds(_:_:_:_:_:)`](cfstringgetlinebounds(__________)~af05c3.md) — Given a range of characters in a string, obtains the line bounds—that is, the indexes of the first character and the final characters of the lines containing the range.

### Comparing Strings

- [`CFStringCompare(_:_:_:)`](cfstringcompare(______)~30fbb8.md) — Compares one string with another string.
- [`CFStringCompareWithOptions(_:_:_:_:)`](cfstringcomparewithoptions(________)~bbeee6.md) — Compares a range of the characters in one string with that of another string.
- [`CFStringCompareWithOptionsAndLocale(_:_:_:_:_:)`](cfstringcomparewithoptionsandlocale(__________)~3cc7b1.md) — Compares a range of the characters in one string with another string using a given locale.
- [`CFStringHasPrefix(_:_:)`](cfstringhasprefix(____)~b52dd0.md) — Determines if the character data of a string begin with a specified sequence of characters.
- [`CFStringHasSuffix(_:_:)`](cfstringhassuffix(____)~df5909.md) — Determines if a string ends with a specified sequence of characters.

### Accessing Characters

- [`CFStringCreateExternalRepresentation(_:_:_:_:)`](cfstringcreateexternalrepresentation(________)~e5f9a9.md) — Creates an “external representation” of a CFString object, that is, a CFData object.
- [`CFStringGetBytes(_:_:_:_:_:_:_:_:)`](cfstringgetbytes(________________)~bd3b68.md) — Fetches a range of the characters from a string into a byte buffer after converting the characters to a specified encoding.
- [`CFStringGetCharacterAtIndex(_:_:)`](cfstringgetcharacteratindex(____)~c46229.md) — Returns the Unicode character at a specified location in a string.
- [`CFStringGetCharacters(_:_:_:)`](cfstringgetcharacters(______)~4b69ca.md) — Copies a range of the Unicode characters from a string to a user-provided buffer.
- [`CFStringGetCharactersPtr(_:)`](cfstringgetcharactersptr(__)~b549b0.md) — Quickly obtains a pointer to the contents of a string as a buffer of Unicode characters.
- [`CFStringGetCharacterFromInlineBuffer(_:_:)`](cfstringgetcharacterfrominlinebuffer(____)~77aeb8.md) — Returns the Unicode character at a specific location in an in-line buffer.
- [`CFStringGetCString(_:_:_:_:)`](cfstringgetcstring(________)~3e992a.md) — Copies the character contents of a string to a local C string buffer after converting the characters to a given encoding.
- [`CFStringGetCStringPtr(_:_:)`](cfstringgetcstringptr(____)~1ee72c.md) — Quickly obtains a pointer to a C-string buffer containing the characters of a string in a given encoding.
- [`CFStringGetLength(_:)`](cfstringgetlength(__)~9c290b.md) — Returns the number (in terms of UTF-16 code pairs) of Unicode characters in a string.
- [`CFStringGetPascalString(_:_:_:_:)`](cfstringgetpascalstring(________)~f1c7d3.md) — Copies the character contents of a CFString object to a local Pascal string buffer after converting the characters to a requested encoding.
- [`CFStringGetPascalStringPtr(_:_:)`](cfstringgetpascalstringptr(____)~553080.md) — Quickly obtains a pointer to a Pascal buffer containing the characters of a string in a given encoding.
- [`CFStringGetRangeOfComposedCharactersAtIndex(_:_:)`](cfstringgetrangeofcomposedcharactersatindex(____)~381bfd.md) — Returns the range of the composed character sequence at a specified index.
- [`CFStringInitInlineBuffer(_:_:_:)`](cfstringinitinlinebuffer(______)~86542d.md) — Initializes an in-line buffer to use for efficient access of a CFString object’s characters.

### Working With Hyphenation

- [`CFStringGetHyphenationLocationBeforeIndex(_:_:_:_:_:_:)`](cfstringgethyphenationlocationbeforeindex(____________)~560cfa.md) — Retrieve the first potential hyphenation location found before the specified location.
- [`CFStringIsHyphenationAvailableForLocale(_:)`](cfstringishyphenationavailableforlocale(__)~baed87.md) — Returns a Boolean value that indicates whether hyphenation data is available.

### Working With Encodings

- [`CFStringConvertEncodingToIANACharSetName(_:)`](cfstringconvertencodingtoianacharsetname(__)~f2f32d.md) — Returns the name of the IANA registry “charset” that is the closest mapping to a specified string encoding.
- [`CFStringConvertEncodingToNSStringEncoding(_:)`](cfstringconvertencodingtonsstringencoding(__)~467bf8.md) — Returns the Cocoa encoding constant that maps most closely to a given Core Foundation encoding constant.
- [`CFStringConvertEncodingToWindowsCodepage(_:)`](cfstringconvertencodingtowindowscodepage(__)~0e9310.md) — Returns the Windows codepage identifier that maps most closely to a given Core Foundation encoding constant.
- [`CFStringConvertIANACharSetNameToEncoding(_:)`](cfstringconvertianacharsetnametoencoding(__)~501d0c.md) — Returns the Core Foundation encoding constant that is the closest mapping to a given IANA registry “charset” name.
- [`CFStringConvertNSStringEncodingToEncoding(_:)`](cfstringconvertnsstringencodingtoencoding(__)~d9b6cc.md) — Returns the Core Foundation encoding constant that is the closest mapping to a given Cocoa encoding.
- [`CFStringConvertWindowsCodepageToEncoding(_:)`](cfstringconvertwindowscodepagetoencoding(__)~1d3e43.md) — Returns the Core Foundation encoding constant that is the closest mapping to a given Windows codepage identifier.
- [`CFStringGetFastestEncoding(_:)`](cfstringgetfastestencoding(__)~17ef58.md) — Returns for a CFString object the character encoding that requires the least conversion time.
- [`CFStringGetListOfAvailableEncodings()`](cfstringgetlistofavailableencodings().md) — Returns a pointer to a list of string encodings supported by the current system.
- [`CFStringGetMaximumSizeForEncoding(_:_:)`](cfstringgetmaximumsizeforencoding(____)~819204.md) — Returns the maximum number of bytes a string of a specified length (in Unicode characters) will take up if encoded in a specified encoding.
- [`CFStringGetMostCompatibleMacStringEncoding(_:)`](cfstringgetmostcompatiblemacstringencoding(__)~0a94a2.md) — Returns the most compatible Mac OS script value for the given input encoding.
- [`CFStringGetNameOfEncoding(_:)`](cfstringgetnameofencoding(__)~50b137.md) — Returns the canonical name of a specified string encoding.
- [`CFStringGetSmallestEncoding(_:)`](cfstringgetsmallestencoding(__)~5fbacd.md) — Returns the smallest encoding on the current system for the character contents of a string.
- [`CFStringGetSystemEncoding()`](cfstringgetsystemencoding().md) — Returns the default encoding used by the operating system when it creates strings.
- [`CFStringIsEncodingAvailable(_:)`](cfstringisencodingavailable(__)~a633a8.md) — Determines whether a given Core Foundation string encoding is available on the current system.

### Getting Numeric Values

- [`CFStringGetDoubleValue(_:)`](cfstringgetdoublevalue(__)~ef9097.md) — Returns the primary `double` value represented by a string.
- [`CFStringGetIntValue(_:)`](cfstringgetintvalue(__)~1e422a.md) — Returns the integer value represented by a string.

### Getting String Properties

- [`CFShowStr(_:)`](cfshowstr(__)~66573c.md) — Prints the attributes of a string during debugging.
- [`CFStringGetTypeID()`](cfstringgettypeid().md) — Returns the type identifier for the CFString opaque type.

### String File System Representations

- [`CFStringCreateWithFileSystemRepresentation(_:_:)`](cfstringcreatewithfilesystemrepresentation(____)~2fe805.md) — Creates a CFString from a zero-terminated POSIX file system representation.
- [`CFStringGetFileSystemRepresentation(_:_:_:)`](cfstringgetfilesystemrepresentation(______)~bac9be.md) — Extracts the contents of a string as a `NULL`-terminated 8-bit string appropriate for passing to POSIX APIs.
- [`CFStringGetMaximumSizeOfFileSystemRepresentation(_:)`](cfstringgetmaximumsizeoffilesystemrepresentation(__)~59d284.md) — Determines the upper bound on the number of bytes required to hold the file system representation of the string.

### Getting Paragraph Bounds

- [`CFStringGetParagraphBounds(_:_:_:_:_:)`](cfstringgetparagraphbounds(__________)~ee09cd.md) — Given a range of characters in a string, obtains the paragraph bounds—that is, the indexes of the first character and the final characters of the paragraph(s) containing the range.

### Managing Surrogates

- [`CFStringGetLongCharacterForSurrogatePair(_:_:)`](cfstringgetlongcharacterforsurrogatepair(____)~e98503.md) — Returns a UTF-32 character that corresponds to a given pair of UTF-16 surrogate characters.
- [`CFStringGetSurrogatePairForLongCharacter(_:_:)`](cfstringgetsurrogatepairforlongcharacter(____)~573db7.md) — Maps a given UTF-32 character to a pair of UTF-16 surrogate characters.
- [`CFStringIsSurrogateHighCharacter(_:)`](cfstringissurrogatehighcharacter(__)~ca6cf2.md) — Returns a Boolean value that indicates whether a given character is a high character in a surrogate pair.
- [`CFStringIsSurrogateLowCharacter(_:)`](cfstringissurrogatelowcharacter(__)~0ee145.md) — Returns a Boolean value that indicates whether a given character is a low character in a surrogate pair.

### Data Types

- [`CFStringEncoding`](cfstringencoding.md) — An integer type for constants used to specify supported string encodings in various CFString functions.
- [`CFStringEncodings`](cfstringencodings.md) — Index type for constants used to specify external string encodings.
- [`CFStringCompareFlags`](cfstringcompareflags.md) — A [`CFOptionFlags`](cfoptionflags.md) type for specifying options for string comparison .
- [`CFStringInlineBuffer`](cfstringinlinebuffer.md) — Defines the buffer and related fields used for in-line buffer access of characters in CFString objects.

### Constants

- [String Comparison Flags](string-comparison-flags.md) — Flags that specify how string comparisons are performed.
- [`CFStringBuiltInEncodings`](cfstringbuiltinencodings.md) — Encodings that are built-in on all platforms on which macOS runs.
- [Invalid String Encoding Flag](invalid-string-encoding-flag.md) — Special value returned from functions to indicate a string encoding that is not supported or recognized by CFString.
- [External String Encodings](external-string-encodings.md) — `CFStringEncoding` constants for encodings that may be supported by CFString.

## Relationships

### Inherited By

- [`CFMutableString`](cfmutablestring.md)

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Related Documentation

- [Property List Programming Topics for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFPropertyLists/CFPropertyLists.html#//apple_ref/doc/uid/10000130i)
- [Data Formatting Guide for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFDataFormatting/Articles/CFDataFormatting.html#//apple_ref/doc/uid/10000176i)
- [String Programming Guide for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFStrings/introCFStrings.html#//apple_ref/doc/uid/10000131i)

### Opaque Types

- [`CFAllocator`](cfallocator.md)
- [`CFArray`](cfarray.md)
- [`CFAttributedString`](cfattributedstring.md)
- [`CFBag`](cfbag.md)
- [`CFBinaryHeap`](cfbinaryheap.md)
- [`CFBitVector`](cfbitvector.md)
- [`CFBoolean`](cfboolean.md)
- [`CFBundle`](cfbundle.md)
- [`CFCalendar`](cfcalendar.md)
- [`CFCharacterSet`](cfcharacterset.md)
- [`CFData`](cfdata.md)
- [`CFDate`](cfdate.md)
- [`CFDateFormatter`](cfdateformatter.md)
- [`CFDictionary`](cfdictionary.md)
- [`CFError`](cferror.md)
