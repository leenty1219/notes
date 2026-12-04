---
title: "CFStringGetPascalString(_:_:_:_:)"
path: /documentation/corefoundation/cfstringgetpascalstring(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringgetpascalstring(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringGetPascalString(_:_:_:_:)

*Function*

Copies the character contents of a CFString object to a local Pascal string buffer after converting the characters to a requested encoding.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringGetPascalString(_ theString: CFString!, _ buffer: StringPtr!, _ bufferSize: CFIndex, _ encoding: CFStringEncoding) -> Bool
```

## Parameters

- `theString`: The string to examine.
- `buffer`: The Pascal string buffer into which to copy the `theString`. The buffer must be at least `bufferSize` bytes in length. On return, contains the converted characters. If there is an error in conversion, the buffer contains only partial results.
- `bufferSize`: The length of the local `buffer` in bytes (accounting for the length byte).
- `encoding`: The string encoding to which the character contents of `theString` should be converted.

## Return Value

`true` if the operation succeeds or `false` if the conversion fails or the provided buffer is too small.

## Discussion

This function is useful when you need your own copy of a CFString object’s character data as a Pascal string. You can also call it as a “backup” operation when a prior call to the [`CFStringGetPascalStringPtr(_:_:)`](cfstringgetpascalstringptr(____)~553080.md) function fails.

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
- [`CFStringGetPascalStringPtr(_:_:)`](cfstringgetpascalstringptr(____)~553080.md) — Quickly obtains a pointer to a Pascal buffer containing the characters of a string in a given encoding.
- [`CFStringGetRangeOfComposedCharactersAtIndex(_:_:)`](cfstringgetrangeofcomposedcharactersatindex(____)~381bfd.md) — Returns the range of the composed character sequence at a specified index.
- [`CFStringInitInlineBuffer(_:_:_:)`](cfstringinitinlinebuffer(______)~86542d.md) — Initializes an in-line buffer to use for efficient access of a CFString object’s characters.
