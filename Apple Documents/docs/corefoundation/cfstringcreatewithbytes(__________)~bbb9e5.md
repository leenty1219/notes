---
title: "CFStringCreateWithBytes(_:_:_:_:_:)"
path: /documentation/corefoundation/cfstringcreatewithbytes(_:_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringcreatewithbytes(_:_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringCreateWithBytes(_:_:_:_:_:)

*Function*

Creates a string from a buffer containing characters in a specified encoding.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringCreateWithBytes(_ alloc: CFAllocator!, _ bytes: UnsafePointer<UInt8>!, _ numBytes: CFIndex, _ encoding: CFStringEncoding, _ isExternalRepresentation: Bool) -> CFString!
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new string. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `bytes`: A buffer containing characters in the encoding specified by `encoding`. The buffer must *not* contain a length byte (as in Pascal buffers) or any terminating `NULL` character (as in C buffers).
- `numBytes`: The number of bytes in `bytes`.
- `encoding`: The string encoding of the characters in the buffer.
- `isExternalRepresentation`: `true` if the characters in the byte buffer are in an “external representation” format—that is, whether the buffer contains a BOM (byte order marker). This is usually the case for bytes that are read in from a text file or received over the network. Otherwise, pass `false`.

## Return Value

An immutable string, or `NULL` if there was a problem creating the object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

This function handles character data in an “external representation” format by interpreting any BOM (byte order marker) character and performing any necessary byte swapping.

## See Also

### Creating a CFString

- [`CFStringCreateArrayBySeparatingStrings(_:_:_:)`](cfstringcreatearraybyseparatingstrings(______)~741ee9.md) — Creates an array of CFString objects from a single CFString object.
- [`CFStringCreateByCombiningStrings(_:_:_:)`](cfstringcreatebycombiningstrings(______)~4ead53.md) — Creates a single string from the individual CFString objects that comprise the elements of an array.
- [`CFStringCreateCopy(_:_:)`](cfstringcreatecopy(____)~096113.md) — Creates an immutable copy of a string.
- [`CFStringCreateFromExternalRepresentation(_:_:_:)`](cfstringcreatefromexternalrepresentation(______)~364185.md) — Creates a string from its “external representation.”
- [`CFStringCreateWithBytesNoCopy(_:_:_:_:_:_:)`](cfstringcreatewithbytesnocopy(____________)~04af8e.md) — Creates a string from a buffer, containing characters in a specified encoding, that might serve as the backing store for the new string.
- [`CFStringCreateWithCharacters(_:_:_:)`](cfstringcreatewithcharacters(______)~32a265.md) — Creates a string from a buffer of Unicode characters.
- [`CFStringCreateWithCharactersNoCopy(_:_:_:_:)`](cfstringcreatewithcharactersnocopy(________)~abc7e2.md) — Creates a string from a buffer of Unicode characters that might serve as the backing store for the object.
- [`CFStringCreateWithCString(_:_:_:)`](cfstringcreatewithcstring(______)~af9e6d.md) — Creates an immutable string from a C string.
- [`CFStringCreateWithCStringNoCopy(_:_:_:_:)`](cfstringcreatewithcstringnocopy(________)~5f69ad.md) — Creates a CFString object from an external C string buffer that might serve as the backing store for the object.
- [`CFStringCreateWithFormatAndArguments(_:_:_:_:)`](cfstringcreatewithformatandarguments(________)~757fe5.md) — Creates an immutable string from a formatted string and a variable number of arguments (specified in a parameter of type `va_list`).
- [`CFStringCreateWithPascalString(_:_:_:)`](cfstringcreatewithpascalstring(______)~461f19.md) — Creates an immutable CFString object from a Pascal string.
- [`CFStringCreateWithPascalStringNoCopy(_:_:_:_:)`](cfstringcreatewithpascalstringnocopy(________)~1573da.md) — Creates a CFString object from an external Pascal string buffer that might serve as the backing store for the object.
- [`CFStringCreateWithSubstring(_:_:_:)`](cfstringcreatewithsubstring(______)~5c7ca0.md) — Creates an immutable string from a segment (substring) of an existing string.
