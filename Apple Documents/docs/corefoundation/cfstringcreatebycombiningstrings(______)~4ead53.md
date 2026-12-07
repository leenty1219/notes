---
title: "CFStringCreateByCombiningStrings(_:_:_:)"
path: /documentation/corefoundation/cfstringcreatebycombiningstrings(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringcreatebycombiningstrings(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringCreateByCombiningStrings(_:_:_:)

*Function*

Creates a single string from the individual CFString objects that comprise the elements of an array.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringCreateByCombiningStrings(_ alloc: CFAllocator!, _ theArray: CFArray!, _ separatorString: CFString!) -> CFString!
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new string. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `theArray`: An array of CFString objects to concatenate.  This value should not be `NULL`.
- `separatorString`: The string to insert between the substrings in the returned string. This value is commonly a whitespace character such as a tab or a newline (carriage return). If this value is not a valid CFString object, an assertion is raised.

## Return Value

A string that contains a concatenation of the strings in `theArray` separated by `separatorString`. The order of the substrings in the string is identical to the order of the elements in `theArray`.

## Discussion

If `theArray` is empty, returns an empty CFString object; if `theArray` contains one CFString object, that object is returned (without the separator string). Returns `NULL` if there was a problem in creating the string. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

See also [`CFStringCreateArrayBySeparatingStrings(_:_:_:)`](cfstringcreatearraybyseparatingstrings(______)~741ee9.md).

## See Also

### Creating a CFString

- [`CFStringCreateArrayBySeparatingStrings(_:_:_:)`](cfstringcreatearraybyseparatingstrings(______)~741ee9.md) — Creates an array of CFString objects from a single CFString object.
- [`CFStringCreateCopy(_:_:)`](cfstringcreatecopy(____)~096113.md) — Creates an immutable copy of a string.
- [`CFStringCreateFromExternalRepresentation(_:_:_:)`](cfstringcreatefromexternalrepresentation(______)~364185.md) — Creates a string from its “external representation.”
- [`CFStringCreateWithBytes(_:_:_:_:_:)`](cfstringcreatewithbytes(__________)~bbb9e5.md) — Creates a string from a buffer containing characters in a specified encoding.
- [`CFStringCreateWithBytesNoCopy(_:_:_:_:_:_:)`](cfstringcreatewithbytesnocopy(____________)~04af8e.md) — Creates a string from a buffer, containing characters in a specified encoding, that might serve as the backing store for the new string.
- [`CFStringCreateWithCharacters(_:_:_:)`](cfstringcreatewithcharacters(______)~32a265.md) — Creates a string from a buffer of Unicode characters.
- [`CFStringCreateWithCharactersNoCopy(_:_:_:_:)`](cfstringcreatewithcharactersnocopy(________)~abc7e2.md) — Creates a string from a buffer of Unicode characters that might serve as the backing store for the object.
- [`CFStringCreateWithCString(_:_:_:)`](cfstringcreatewithcstring(______)~af9e6d.md) — Creates an immutable string from a C string.
- [`CFStringCreateWithCStringNoCopy(_:_:_:_:)`](cfstringcreatewithcstringnocopy(________)~5f69ad.md) — Creates a CFString object from an external C string buffer that might serve as the backing store for the object.
- [`CFStringCreateWithFormatAndArguments(_:_:_:_:)`](cfstringcreatewithformatandarguments(________)~757fe5.md) — Creates an immutable string from a formatted string and a variable number of arguments (specified in a parameter of type `va_list`).
- [`CFStringCreateWithPascalString(_:_:_:)`](cfstringcreatewithpascalstring(______)~461f19.md) — Creates an immutable CFString object from a Pascal string.
- [`CFStringCreateWithPascalStringNoCopy(_:_:_:_:)`](cfstringcreatewithpascalstringnocopy(________)~1573da.md) — Creates a CFString object from an external Pascal string buffer that might serve as the backing store for the object.
- [`CFStringCreateWithSubstring(_:_:_:)`](cfstringcreatewithsubstring(______)~5c7ca0.md) — Creates an immutable string from a segment (substring) of an existing string.
