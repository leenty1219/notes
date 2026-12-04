---
title: "CFStringFindAndReplace(_:_:_:_:_:)"
path: /documentation/corefoundation/cfstringfindandreplace(_:_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringfindandreplace(_:_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringFindAndReplace(_:_:_:_:_:)

*Function*

Replaces all occurrences of a substring within a given range.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringFindAndReplace(_ theString: CFMutableString!, _ stringToFind: CFString!, _ replacementString: CFString!, _ rangeToSearch: CFRange, _ compareOptions: CFStringCompareFlags) -> CFIndex
```

## Parameters

- `theString`: The string to modify.
- `stringToFind`: The substring to search for in `theString`.
- `replacementString`: The replacement string for `stringToFind`.
- `rangeToSearch`: The range within which to search in `theString`.
- `compareOptions`: Flags that select different types of comparisons, such as localized comparison, case-insensitive comparison, and non-literal comparison. If you want the default comparison behavior, pass `0`. See [`CFStringCompareFlags`](cfstringcompareflags.md) for the available flags.

## Return Value

The number of instances of `stringToFind` that were replaced.

## Discussion

The possible values of `compareOptions` are combinations of the [`compareCaseInsensitive`](cfstringcompareflags/comparecaseinsensitive.md), [`compareBackwards`](cfstringcompareflags/comparebackwards.md), [`compareNonliteral`](cfstringcompareflags/comparenonliteral.md), and [`compareAnchored`](cfstringcompareflags/compareanchored.md) constants.

The `kCFCompareBackwards` option can be used to replace a substring starting from the end, which could produce different results. For example, if the parameter `theString` is “AAAAA”, `stringToFind` is “AA”, and `replacementString` is “B”, then the result is normally “BBA”. However, if the `kCFCompareBackwards` constant is used, the result is “ABB.”

The `kCFCompareAnchored` option assures that only anchored but multiple instances are found (the instances must be consecutive at start or end). For example, if the parameter `theString` is “AAXAA”, `stringToFind` is “A”, and `replacementString` is “B”, then the result is normally “BBXBB.” However, if the `kCFCompareAnchored` constant is used, the result is “BBXAA.”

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
- [`CFStringFold(_:_:_:)`](cfstringfold(______)~410421.md) — Folds a given string into the form specified by optional flags.
- [`CFStringInsert(_:_:_:)`](cfstringinsert(______)~853a34.md) — Inserts a string at a specified location in the character buffer of a CFMutableString object.
- [`CFStringLowercase(_:_:)`](cfstringlowercase(____)~6ae5b5.md) — Changes all uppercase alphabetical characters in a CFMutableString to lowercase.
- [`CFStringNormalize(_:_:)`](cfstringnormalize(____)~47d82c.md) — Normalizes the string into the specified form as described in Unicode Technical Report #15.
- [`CFStringPad(_:_:_:_:)`](cfstringpad(________)~a79ca4.md) — Enlarges a string, padding it with specified characters, or truncates the string.
