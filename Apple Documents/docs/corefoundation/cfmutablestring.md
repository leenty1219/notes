---
title: "CFMutableString"
path: /documentation/corefoundation/cfmutablestring
url: https://developer.apple.com/documentation/corefoundation/cfmutablestring
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMutableString

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFMutableString
```

## Overview

CFMutableString manages dynamic strings. The basic interface for managing strings is provided by [`CFString`](cfstring.md). CFMutableString adds functions to modify the contents of a string.

CFMutableString is “toll-free bridged” with its Cocoa Foundation counterpart, [`NSMutableString`](../foundation/nsmutablestring.md). This means that the Core Foundation type is interchangeable in function or method calls with the bridged Foundation object. Therefore, in a method where you see an `NSMutableString *` parameter, you can pass in a `CFMutableStringRef`, and in a function where you see a `CFMutableStringRef` parameter, you can pass in an NSMutableString instance. This also applies to concrete subclasses of NSMutableString. See [Toll-Free Bridged Types](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFDesignConcepts/Articles/tollFreeBridgedTypes.html#//apple_ref/doc/uid/TP40010677) for more information on toll-free bridging.

## Topics

### CFMutableString Miscellaneous Functions

- [`CFStringAppend(_:_:)`](cfstringappend(____)~563d9d.md) — Appends the characters of a string to those of a CFMutableString object.
- [`CFStringAppendCharacters(_:_:_:)`](cfstringappendcharacters(______)~565cf5.md) — Appends a buffer of Unicode characters to the character contents of a CFMutableString object.
- [`CFStringAppendCString(_:_:_:)`](cfstringappendcstring(______)~7b5454.md) — Appends a C string to the character contents of a CFMutableString object.
- [`CFStringAppendFormatAndArguments(_:_:_:_:)`](cfstringappendformatandarguments(________)~a70275.md) — Appends a formatted string to the character contents of a CFMutableString object.
- [`CFStringAppendPascalString(_:_:_:)`](cfstringappendpascalstring(______)~b571e4.md) — Appends a Pascal string to the character contents of a CFMutableString object.
- [`CFStringCapitalize(_:_:)`](cfstringcapitalize(____)~b07d26.md) — Changes the first character in each word of a string to uppercase (if it is a lowercase alphabetical character).
- [`CFStringCreateMutable(_:_:)`](cfstringcreatemutable(____)~9a6f69.md) — Creates an empty CFMutableString object.
- [`CFStringCreateMutableCopy(_:_:_:)`](cfstringcreatemutablecopy(______)~11ee25.md) — Creates a mutable copy of a string.
- [`CFStringCreateMutableWithExternalCharactersNoCopy(_:_:_:_:_:)`](cfstringcreatemutablewithexternalcharactersnocopy(__________)~2ab049.md) — Creates a CFMutableString object whose Unicode character buffer is controlled externally.
- [`CFStringDelete(_:_:)`](cfstringdelete(____)~06b44e.md) — Deletes a range of characters in a string.
- [`CFStringFindAndReplace(_:_:_:_:_:)`](cfstringfindandreplace(__________)~081fda.md) — Replaces all occurrences of a substring within a given range.
- [`CFStringFold(_:_:_:)`](cfstringfold(______)~410421.md) — Folds a given string into the form specified by optional flags.
- [`CFStringInsert(_:_:_:)`](cfstringinsert(______)~853a34.md) — Inserts a string at a specified location in the character buffer of a CFMutableString object.
- [`CFStringLowercase(_:_:)`](cfstringlowercase(____)~6ae5b5.md) — Changes all uppercase alphabetical characters in a CFMutableString to lowercase.
- [`CFStringNormalize(_:_:)`](cfstringnormalize(____)~47d82c.md) — Normalizes the string into the specified form as described in Unicode Technical Report #15.
- [`CFStringPad(_:_:_:_:)`](cfstringpad(________)~a79ca4.md) — Enlarges a string, padding it with specified characters, or truncates the string.
- [`CFStringReplace(_:_:_:)`](cfstringreplace(______)~d86dcd.md) — Replaces part of the character contents of a CFMutableString object with another string.
- [`CFStringReplaceAll(_:_:)`](cfstringreplaceall(____)~e7b274.md) — Replaces all characters of a CFMutableString object with other characters.
- [`CFStringSetExternalCharactersNoCopy(_:_:_:_:)`](cfstringsetexternalcharactersnocopy(________)~3916fe.md) — Notifies a CFMutableString object that its external backing store of Unicode characters has changed.
- [`CFStringTransform(_:_:_:_:)`](cfstringtransform(________)~669e37.md) — Perform in-place transliteration on a mutable string.
- [`CFStringTrim(_:_:)`](cfstringtrim(____)~e1cc26.md) — Trims a specified substring from the beginning and end of a CFMutableString object.
- [`CFStringTrimWhitespace(_:)`](cfstringtrimwhitespace(__)~c3a7a8.md) — Trims whitespace from the beginning and end of a CFMutableString object.
- [`CFStringUppercase(_:_:)`](cfstringuppercase(____)~931fb1.md) — Changes all lowercase alphabetical characters in a CFMutableString object to uppercase.

### Constants

- [`CFStringNormalizationForm`](cfstringnormalizationform.md) — Unicode normalization forms as described in Unicode Technical Report #15.
- [Transform Identifiers for CFStringTransform](transform-identifiers-for-cfstringtransform.md) — Constants that identify transforms used with [`CFStringTransform(_:_:_:_:)`](cfstringtransform(________)~669e37.md).

## Relationships

### Inherits From

- [`CFString`](cfstring.md)

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Related Documentation

- [Property List Programming Topics for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFPropertyLists/CFPropertyLists.html#//apple_ref/doc/uid/10000130i)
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
