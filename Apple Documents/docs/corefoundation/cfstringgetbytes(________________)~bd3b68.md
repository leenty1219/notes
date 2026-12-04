---
title: "CFStringGetBytes(_:_:_:_:_:_:_:_:)"
path: /documentation/corefoundation/cfstringgetbytes(_:_:_:_:_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringgetbytes(_:_:_:_:_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringGetBytes(_:_:_:_:_:_:_:_:)

*Function*

Fetches a range of the characters from a string into a byte buffer after converting the characters to a specified encoding.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringGetBytes(_ theString: CFString!, _ range: CFRange, _ encoding: CFStringEncoding, _ lossByte: UInt8, _ isExternalRepresentation: Bool, _ buffer: UnsafeMutablePointer<UInt8>!, _ maxBufLen: CFIndex, _ usedBufLen: UnsafeMutablePointer<CFIndex>!) -> CFIndex
```

## Parameters

- `theString`: The string upon which to operate.
- `range`: The range of characters in `theString` to process. The specified range must not exceed the length of the string.
- `encoding`: The string encoding of the characters to copy to the byte buffer. 8, 16, and 32-bit encodings are supported.
- `lossByte`: A character (for example, ‘?’) that should be substituted for characters that cannot be converted to the specified encoding. Pass `0` if you do not want lossy conversion to occur.
- `isExternalRepresentation`: `true` if you want the result to be in an “external representation” format, otherwise `false`. In an “external representation” format, the result may contain a byte order marker (BOM) specifying endianness and this function might have to perform byte swapping.
- `buffer`: The byte buffer into which the converted characters are written. The buffer can be allocated on the heap or stack. Pass `NULL` if you do not want conversion to take place but instead want to know if conversion will succeed (the function result is greater than `0`) and, if so, how many bytes are required (`usedBufLen`).
- `maxBufLen`: The size of `buffer` and the maximum number of bytes that can be written to it.
- `usedBufLen`: On return, the number of converted bytes actually in `buffer`. You may pass `NULL` if you are not interested in this information.

## Return Value

The number of characters converted.

## Discussion

This function is the basic encoding-conversion function for CFString objects. As with the other functions that get the character contents of CFString objects, it allows conversion to a supported 8-bit encoding. Unlike most of those other functions, it also allows “lossy conversion.” The function permits the specification of a “loss byte” in a parameter; if a character cannot be converted this character is substituted and conversion proceeds. (With the other functions, conversion stops at the first error and the operation fails.)

Because this function takes a range and returns the number of characters converted, it can be called repeatedly with a small fixed size buffer and different ranges of the string to do the conversion incrementally.

This function also handles any necessary manipulation of character data in an “external representation” format. This format makes the data portable and persistent (disk-writable); in Unicode it often includes a BOM (byte order marker) that specifies the endianness of the data.

The [`CFStringCreateExternalRepresentation(_:_:_:_:)`](cfstringcreateexternalrepresentation(________)~e5f9a9.md) function also handles external representations and performs lossy conversions. The complementary function [`CFStringCreateWithBytes(_:_:_:_:_:)`](cfstringcreatewithbytes(__________)~bbb9e5.md) creates a string from the characters in a byte buffer.

## See Also

### Accessing Characters

- [`CFStringCreateExternalRepresentation(_:_:_:_:)`](cfstringcreateexternalrepresentation(________)~e5f9a9.md) — Creates an “external representation” of a CFString object, that is, a CFData object.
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
