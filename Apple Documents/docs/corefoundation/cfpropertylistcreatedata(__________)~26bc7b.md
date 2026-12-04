---
title: "CFPropertyListCreateData(_:_:_:_:_:)"
path: /documentation/corefoundation/cfpropertylistcreatedata(_:_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfpropertylistcreatedata(_:_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFPropertyListCreateData(_:_:_:_:_:)

*Function*

Returns a CFData object containing a serialized representation of a given property list in a specified format.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFPropertyListCreateData(_ allocator: CFAllocator!, _ propertyList: CFPropertyList!, _ format: CFPropertyListFormat, _ options: CFOptionFlags, _ error: UnsafeMutablePointer<Unmanaged<CFError>?>!) -> Unmanaged<CFData>!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new data object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `propertyList`: The property list to write out.
- `format`: A CFPropertyListFormat constant to specify the data format. See [`CFPropertyListFormat`](cfpropertylistformat.md) for possible values.
- `options`: This parameter is currently unused and should be set to `0`.
- `error`: If this parameter is non-NULL, if an error occurs, on return this will contain a CFError error describing the problem. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Return Value

A CFData object containing a serialized representation of `propertyList` in a the format specified by `format`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

## See Also

### Exporting a Property List

- [`CFPropertyListWrite(_:_:_:_:_:)`](cfpropertylistwrite(__________)~de94f2.md) — Write the bytes of a serialized property list out to a stream.
- [`CFPropertyListCreateXMLData(_:_:)`](cfpropertylistcreatexmldata(____)~9eb8f3.md) — Creates an XML representation of the specified property list. *(deprecated)*
- [`CFPropertyListWriteToStream(_:_:_:_:)`](cfpropertylistwritetostream(________)~985a08.md) — Writes the bytes of a property list serialization out to a stream. *(deprecated)*
