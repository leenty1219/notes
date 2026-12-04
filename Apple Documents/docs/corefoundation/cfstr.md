---
title: "CFSTR"
path: /documentation/corefoundation/cfstr
url: https://developer.apple.com/documentation/corefoundation/cfstr
kind: macro
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSTR

*Macro*

Creates an immutable string from a constant compile-time string.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
#define CFSTR(cStr)
```

## Parameters

- `cStr`: A constant C string (that is, text enclosed in double-quotation marks) from which the string is to be created.

## Return Value

An immutable string, or `NULL` if there was a problem creating the object. The returned object is a constant. You may retain and release it, similar to other immutable CFString objects, but are not required to do so—it will remain valid until the program terminates.

## Discussion

The `CFSTR` macro is a convenient way to create CFString representations of constant compile-time strings.

A value returned by `CFSTR` has the following semantics:

- Values returned from `CFSTR` are not released by CFString—they are guaranteed to be valid until the program terminates.
- You can retain and release values returned from `CFSTR` in a balanced fashion, like any other CFString, but you are not required to do so.

> **Note**
>
>  When using this macro as an initializer, you must build using the `-fconstant-cfstrings` compiler flag.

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
- [`CFStringCreateWithFormat`](cfstringcreatewithformat.md) — Creates an immutable string from a formatted string and a variable number of arguments.
- [`CFStringCreateWithFormatAndArguments(_:_:_:_:)`](cfstringcreatewithformatandarguments(________)~757fe5.md) — Creates an immutable string from a formatted string and a variable number of arguments (specified in a parameter of type `va_list`).
- [`CFStringCreateWithPascalString(_:_:_:)`](cfstringcreatewithpascalstring(______)~461f19.md) — Creates an immutable CFString object from a Pascal string.
- [`CFStringCreateWithPascalStringNoCopy(_:_:_:_:)`](cfstringcreatewithpascalstringnocopy(________)~1573da.md) — Creates a CFString object from an external Pascal string buffer that might serve as the backing store for the object.
- [`CFStringCreateWithSubstring(_:_:_:)`](cfstringcreatewithsubstring(______)~5c7ca0.md) — Creates an immutable string from a segment (substring) of an existing string.
