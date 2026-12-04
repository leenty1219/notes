---
title: "CFStringGetCharacterFromInlineBuffer(_:_:)"
path: /documentation/corefoundation/cfstringgetcharacterfrominlinebuffer(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringgetcharacterfrominlinebuffer(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringGetCharacterFromInlineBuffer(_:_:)

*Function*

Returns the Unicode character at a specific location in an in-line buffer.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringGetCharacterFromInlineBuffer(_ buf: UnsafeMutablePointer<CFStringInlineBuffer>!, _ idx: CFIndex) -> UniChar
```

## Parameters

- `buf`: The initialized CFStringInlineBuffer structure in which the characters are stored. You should initialize the structure with the [`CFStringInitInlineBuffer(_:_:_:)`](cfstringinitinlinebuffer(______)~86542d.md) function.
- `idx`: The location of a character in the in-line buffer `buf`. This index is relative to the range specified when `buf` was created.

## Return Value

A Unicode character, or `0` if a location outside the original range is specified.

## Discussion

This function accesses one of the characters of a string written to an in-line buffer. It is typically called from within a loop to access each character in the buffer in sequence. You should initialize the buffer with the [`CFStringInitInlineBuffer(_:_:_:)`](cfstringinitinlinebuffer(______)~86542d.md) function. The in-line buffer functions, along with the [`CFStringInlineBuffer`](cfstringinlinebuffer.md) structure, give you fast access to the characters of a CFString object. The technique for in-line buffer access combines the convenience of one-at-a-time character access with the efficiency of bulk access.

## See Also

### Accessing Characters

- [`CFStringCreateExternalRepresentation(_:_:_:_:)`](cfstringcreateexternalrepresentation(________)~e5f9a9.md) — Creates an “external representation” of a CFString object, that is, a CFData object.
- [`CFStringGetBytes(_:_:_:_:_:_:_:_:)`](cfstringgetbytes(________________)~bd3b68.md) — Fetches a range of the characters from a string into a byte buffer after converting the characters to a specified encoding.
- [`CFStringGetCharacterAtIndex(_:_:)`](cfstringgetcharacteratindex(____)~c46229.md) — Returns the Unicode character at a specified location in a string.
- [`CFStringGetCharacters(_:_:_:)`](cfstringgetcharacters(______)~4b69ca.md) — Copies a range of the Unicode characters from a string to a user-provided buffer.
- [`CFStringGetCharactersPtr(_:)`](cfstringgetcharactersptr(__)~b549b0.md) — Quickly obtains a pointer to the contents of a string as a buffer of Unicode characters.
- [`CFStringGetCString(_:_:_:_:)`](cfstringgetcstring(________)~3e992a.md) — Copies the character contents of a string to a local C string buffer after converting the characters to a given encoding.
- [`CFStringGetCStringPtr(_:_:)`](cfstringgetcstringptr(____)~1ee72c.md) — Quickly obtains a pointer to a C-string buffer containing the characters of a string in a given encoding.
- [`CFStringGetLength(_:)`](cfstringgetlength(__)~9c290b.md) — Returns the number (in terms of UTF-16 code pairs) of Unicode characters in a string.
- [`CFStringGetPascalString(_:_:_:_:)`](cfstringgetpascalstring(________)~f1c7d3.md) — Copies the character contents of a CFString object to a local Pascal string buffer after converting the characters to a requested encoding.
- [`CFStringGetPascalStringPtr(_:_:)`](cfstringgetpascalstringptr(____)~553080.md) — Quickly obtains a pointer to a Pascal buffer containing the characters of a string in a given encoding.
- [`CFStringGetRangeOfComposedCharactersAtIndex(_:_:)`](cfstringgetrangeofcomposedcharactersatindex(____)~381bfd.md) — Returns the range of the composed character sequence at a specified index.
- [`CFStringInitInlineBuffer(_:_:_:)`](cfstringinitinlinebuffer(______)~86542d.md) — Initializes an in-line buffer to use for efficient access of a CFString object’s characters.
