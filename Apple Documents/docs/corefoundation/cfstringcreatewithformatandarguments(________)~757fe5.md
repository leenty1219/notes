---
title: "CFStringCreateWithFormatAndArguments(_:_:_:_:)"
path: /documentation/corefoundation/cfstringcreatewithformatandarguments(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringcreatewithformatandarguments(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringCreateWithFormatAndArguments(_:_:_:_:)

*Function*

Creates an immutable string from a formatted string and a variable number of arguments (specified in a parameter of type `va_list`).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringCreateWithFormatAndArguments(_ alloc: CFAllocator!, _ formatOptions: CFDictionary!, _ format: CFString!, _ arguments: CVaListPointer) -> CFString!
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new string. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `formatOptions`: A CFDictionary object containing formatting options for the string (such as the thousand-separator character, which is dependent on locale). Currently, these options are an unimplemented feature.
- `format`: The formatted string with `printf`-style specifiers. For information on supported specifiers, see [String Format Specifiers](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFStrings/formatSpecifiers.html#//apple_ref/doc/uid/TP40004265).
- `arguments`: The variable argument list of values to be inserted into the formatted string contained in `format`.

## Return Value

An immutable string, or `NULL` if there was a problem creating the object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

The programming interface for variable argument lists (`va_list`, `va_start`, `va_end`, and so forth) is declared in the standard C header file `stdarg.h`.

## See Also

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
- [`CFStringCreateWithPascalString(_:_:_:)`](cfstringcreatewithpascalstring(______)~461f19.md) — Creates an immutable CFString object from a Pascal string.
- [`CFStringCreateWithPascalStringNoCopy(_:_:_:_:)`](cfstringcreatewithpascalstringnocopy(________)~1573da.md) — Creates a CFString object from an external Pascal string buffer that might serve as the backing store for the object.
- [`CFStringCreateWithSubstring(_:_:_:)`](cfstringcreatewithsubstring(______)~5c7ca0.md) — Creates an immutable string from a segment (substring) of an existing string.
