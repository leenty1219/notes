---
title: "CFStringTransform(_:_:_:_:)"
path: /documentation/corefoundation/cfstringtransform(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringtransform(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringTransform(_:_:_:_:)

*Function*

Perform in-place transliteration on a mutable string.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringTransform(_ string: CFMutableString!, _ range: UnsafeMutablePointer<CFRange>!, _ transform: CFString!, _ reverse: Bool) -> Bool
```

## Parameters

- `string`: The string to transform.
- `range`: A pointer to the range over which the transformation is applied. `NULL` causes the whole string to be transformed. On return, `range` is modified to reflect the new range corresponding to the original range.
- `transform`: A CFString object that identifies the transformation to apply. For a list of valid values, see [Transform Identifiers for CFStringTransform](transform-identifiers-for-cfstringtransform.md). In macOS 10.4 and later, you can also use any valid ICU transform ID defined in the [ICU User Guide for Transforms](https://unicode-org.github.io/icu/userguide/transforms/general/).
- `reverse`: A Boolean that, if `true`, specifies that the inverse transform should be used (if it exists).

## Return Value

`true` if the transform is successful; otherwise `false`.

## Discussion

The transformation represented by `transform` is applied to the given range of `string`, modifying it in place. Only the specified range is modified, but the transform may look at portions of the string outside that range for context. Reasons that the transform may be unsuccessful include an invalid transform identifier, and attempting to reverse an irreversible transform.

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
- [`CFStringLowercase(_:_:)`](cfstringlowercase(____)~6ae5b5.md) — Changes all uppercase alphabetical characters in a CFMutableString to lowercase.
- [`CFStringNormalize(_:_:)`](cfstringnormalize(____)~47d82c.md) — Normalizes the string into the specified form as described in Unicode Technical Report #15.
