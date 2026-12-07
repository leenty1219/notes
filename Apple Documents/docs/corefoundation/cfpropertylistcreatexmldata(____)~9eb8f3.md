---
title: "CFPropertyListCreateXMLData(_:_:)"
path: /documentation/corefoundation/cfpropertylistcreatexmldata(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfpropertylistcreatexmldata(_:_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# CFPropertyListCreateXMLData(_:_:)

*Function*

Creates an XML representation of the specified property list.

**Availability:** iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func CFPropertyListCreateXMLData(_ allocator: CFAllocator!, _ propertyList: CFPropertyList!) -> Unmanaged<CFData>!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new data object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `propertyList`: The property list to convert. This may be any of the standard property list objects, for example a CFArray or a CFDictionary object.

## Return Value

A CFData object containing the XML data. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

> **Warning**
>
>  This function is obsolete and will be deprecated soon. Use [`CFPropertyListCreateData(_:_:_:_:_:)`](cfpropertylistcreatedata(__________)~26bc7b.md) instead.

## See Also

### Exporting a Property List

- [`CFPropertyListCreateData(_:_:_:_:_:)`](cfpropertylistcreatedata(__________)~26bc7b.md) — Returns a CFData object containing a serialized representation of a given property list in a specified format.
- [`CFPropertyListWrite(_:_:_:_:_:)`](cfpropertylistwrite(__________)~de94f2.md) — Write the bytes of a serialized property list out to a stream.
- [`CFPropertyListWriteToStream(_:_:_:_:)`](cfpropertylistwritetostream(________)~985a08.md) — Writes the bytes of a property list serialization out to a stream. *(deprecated)*
