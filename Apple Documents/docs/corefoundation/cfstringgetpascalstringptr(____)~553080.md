---
title: "CFStringGetPascalStringPtr(_:_:)"
path: /documentation/corefoundation/cfstringgetpascalstringptr(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringgetpascalstringptr(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringGetPascalStringPtr(_:_:)

*Function*

Quickly obtains a pointer to a Pascal buffer containing the characters of a string in a given encoding.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringGetPascalStringPtr(_ theString: CFString!, _ encoding: CFStringEncoding) -> ConstStringPtr!
```

## Parameters

- `theString`: The string to examine.
- `encoding`: The string encoding to which the character contents of `theString` should be converted.

## Return Value

A pointer to a Pascal string buffer or `NULL` if the internal storage of theString does not allow this to be returned efficiently.

## Discussion

This function either returns the requested pointer immediately, with no memory allocations and no copying, in constant time, or returns `NULL`. If the latter is returned, call an alternative function such as the [`CFStringGetPascalString(_:_:_:_:)`](cfstringgetpascalstring(________)~f1c7d3.md) function to extract the characters.

Whether or not this function returns a valid pointer or `NULL` depends on many factors, all of which depend on how the string was created and its properties. In addition, the function result might change between different releases and on different platforms. So do not count on receiving a non-`NULL` result from this function under any circumstances.

## See Also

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
- [`CFStringGetRangeOfComposedCharactersAtIndex(_:_:)`](cfstringgetrangeofcomposedcharactersatindex(____)~381bfd.md) — Returns the range of the composed character sequence at a specified index.
- [`CFStringInitInlineBuffer(_:_:_:)`](cfstringinitinlinebuffer(______)~86542d.md) — Initializes an in-line buffer to use for efficient access of a CFString object’s characters.
