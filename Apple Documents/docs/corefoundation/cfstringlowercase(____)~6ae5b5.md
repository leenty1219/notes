---
title: "CFStringLowercase(_:_:)"
path: /documentation/corefoundation/cfstringlowercase(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringlowercase(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringLowercase(_:_:)

*Function*

Changes all uppercase alphabetical characters in a CFMutableString to lowercase.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringLowercase(_ theString: CFMutableString!, _ locale: CFLocale!)
```

## Parameters

- `theString`: The string to be lowercased. If this value is not a CFMutableString object, an assertion is raised.
- `locale`: The locale to use when the lowercasing operation is performed. Prior to OS X v10.3 this parameter was an untyped pointer and not used.

  The locale argument affects the case mapping algorithm. For example, for the Turkish locale, case-insensitive compare matches “I” to “ı” (Unicode code point U+0131, Latin Small Dotless I), not the normal “i” character.

## Discussion

The `locale` parameter type changed from void * to CFLocaleRef in OS X v10.3.

## See Also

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
- [`CFStringNormalize(_:_:)`](cfstringnormalize(____)~47d82c.md) — Normalizes the string into the specified form as described in Unicode Technical Report #15.
- [`CFStringPad(_:_:_:_:)`](cfstringpad(________)~a79ca4.md) — Enlarges a string, padding it with specified characters, or truncates the string.
