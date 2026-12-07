---
title: "CFStringCreateWithCStringNoCopy(_:_:_:_:)"
path: /documentation/corefoundation/cfstringcreatewithcstringnocopy(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringcreatewithcstringnocopy(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringCreateWithCStringNoCopy(_:_:_:_:)

*Function*

Creates a CFString object from an external C string buffer that might serve as the backing store for the object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringCreateWithCStringNoCopy(_ alloc: CFAllocator!, _ cStr: UnsafePointer<CChar>!, _ encoding: CFStringEncoding, _ contentsDeallocator: CFAllocator!) -> CFString!
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new string. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `cStr`: The `NULL`-terminated C string to be used to create the CFString object.  The string must use an 8-bit encoding.
- `encoding`: The encoding of the characters in the C string. The encoding must specify an 8-bit encoding.
- `contentsDeallocator`: The CFAllocator object to use to deallocate the external string buffer when it is no longer needed. You can pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to request the default allocator for this purpose. If the buffer does not need to be deallocated, or if you want to assume responsibility for deallocating the buffer (and not have the CFString object deallocate it), pass [`kCFAllocatorNull`](kcfallocatornull.md).

## Return Value

An immutable string containing `cStr` (after stripping off the `NULL` terminating character), or `NULL` if there was a problem creating the object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

A C string is a string of 8-bit characters terminated with an 8-bit `NULL`. Unichar and Unichar32 are not considered C strings.

Unless the situation warrants otherwise, the created object does not copy the external buffer to internal storage but instead uses the buffer as its backing store. However, you should never assume that the object is using the external buffer since the object might copy the buffer to internal storage or even dump the buffer altogether and store the characters in another way.

The function includes a `contentsDeallocator` parameter with which to specify an allocator to use for deallocating the external buffer when the CFString object is deallocated. If you want to assume responsibility for deallocating this memory, specify [`kCFAllocatorNull`](kcfallocatornull.md) for this parameter.

If at creation time the CFString object decides it can’t use the buffer, and the function specifies a `contentsDeallocator` allocator, it will use this allocator to free the buffer at that time.

### Special Considerations

If an error occurs during the creation of the string, then `cStr` is not deallocated. In this case, the caller is responsible for freeing the buffer. This allows the caller to continue trying to create a string with the buffer, without having the buffer deallocated.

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
- [`CFStringCreateWithFormatAndArguments(_:_:_:_:)`](cfstringcreatewithformatandarguments(________)~757fe5.md) — Creates an immutable string from a formatted string and a variable number of arguments (specified in a parameter of type `va_list`).
- [`CFStringCreateWithPascalString(_:_:_:)`](cfstringcreatewithpascalstring(______)~461f19.md) — Creates an immutable CFString object from a Pascal string.
- [`CFStringCreateWithPascalStringNoCopy(_:_:_:_:)`](cfstringcreatewithpascalstringnocopy(________)~1573da.md) — Creates a CFString object from an external Pascal string buffer that might serve as the backing store for the object.
- [`CFStringCreateWithSubstring(_:_:_:)`](cfstringcreatewithsubstring(______)~5c7ca0.md) — Creates an immutable string from a segment (substring) of an existing string.
