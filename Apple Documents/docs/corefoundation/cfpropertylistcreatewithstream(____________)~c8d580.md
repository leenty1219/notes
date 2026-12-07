---
title: "CFPropertyListCreateWithStream(_:_:_:_:_:_:)"
path: /documentation/corefoundation/cfpropertylistcreatewithstream(_:_:_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfpropertylistcreatewithstream(_:_:_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFPropertyListCreateWithStream(_:_:_:_:_:_:)

*Function*

Create and return a property list with a CFReadStream input.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFPropertyListCreateWithStream(_ allocator: CFAllocator!, _ stream: CFReadStream!, _ streamLength: CFIndex, _ options: CFOptionFlags, _ format: UnsafeMutablePointer<CFPropertyListFormat>!, _ error: UnsafeMutablePointer<Unmanaged<CFError>?>!) -> Unmanaged<CFPropertyList>!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new property list object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `stream`: A CFReadStream that contains a serialized representation of a property list.
- `streamLength`: The number of bytes to read from the stream. Pass `0` to read until the end of the stream is detected.
- `options`: A [`CFPropertyListMutabilityOptions`](cfpropertylistmutabilityoptions.md) constant to specify the mutability of the returned property list—see [Property List Mutability Options](property_list_mutability_options.md) for possible values.
- `format`: If this parameter is non-`NULL`, on return it will be set to the format of the data. See [`CFPropertyListFormat`](cfpropertylistformat.md) for possible values.
- `error`: If this parameter is non-`NULL`, if an error occurs, on return this will contain a CFError error describing the problem. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Return Value

A new property list created from the data in `stream`. If an error occurs while parsing the data, returns `NULL`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Creating a Property List

- [`CFPropertyListCreateWithData(_:_:_:_:_:)`](cfpropertylistcreatewithdata(__________)~5850e0.md) — Creates a property list from a given CFData object.
- [`CFPropertyListCreateDeepCopy(_:_:_:)`](cfpropertylistcreatedeepcopy(______)~e864f5.md) — Recursively creates a copy of a given property list.
- [`CFPropertyListCreateFromXMLData(_:_:_:_:)`](cfpropertylistcreatefromxmldata(________)~5ca43e.md) — Creates a property list using the specified XML or binary property list data. *(deprecated)*
- [`CFPropertyListCreateFromStream(_:_:_:_:_:_:)`](cfpropertylistcreatefromstream(____________)~d8bf71.md) — Creates a property list using data from a stream. *(deprecated)*
