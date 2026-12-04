---
title: "CFPropertyListCreateFromStream(_:_:_:_:_:_:)"
path: /documentation/corefoundation/cfpropertylistcreatefromstream(_:_:_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfpropertylistcreatefromstream(_:_:_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.2+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# CFPropertyListCreateFromStream(_:_:_:_:_:_:)

*Function*

Creates a property list using data from a stream.

**Availability:** iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.2+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func CFPropertyListCreateFromStream(_ allocator: CFAllocator!, _ stream: CFReadStream!, _ streamLength: CFIndex, _ mutabilityOption: CFOptionFlags, _ format: UnsafeMutablePointer<CFPropertyListFormat>!, _ errorString: UnsafeMutablePointer<Unmanaged<CFString>?>!) -> Unmanaged<CFPropertyList>!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new property list. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `stream`: The stream whose data contains the content. The stream must be opened and configured—this function simply reads bytes from the stream. The stream may contain any supported property list type (see [`CFPropertyListFormat`](cfpropertylistformat.md)).
- `streamLength`: The number of bytes to read. If `0`, this function will read to the end of the stream.
- `mutabilityOption`: A constant that specifies the degree of mutability for the returned property list. See [Property List Mutability Options](property_list_mutability_options.md) for descriptions of possible values.
- `format`: A constant that specifies the format of the property list. See [`CFPropertyListFormat`](cfpropertylistformat.md) for possible values.
- `errorString`: On return, `NULL` if the conversion is successful, otherwise a string that describes the nature of the error. Error messages are not localized, but may be in the future, so they are not suitable for comparison.

  Pass `NULL` if you do not wish to receive an error string. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Return Value

A new property list initialized with the data contained in `stream`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

This function simply reads bytes from `stream` starting at the current location to the end, which is expected to be the end of the property list, or up to the number of bytes specified by `streamLength` if it is not `0`.

### Special Considerations

> **Warning**
>
>  This function is obsolete and will be deprecated soon. Use [`CFPropertyListCreateWithStream(_:_:_:_:_:_:)`](cfpropertylistcreatewithstream(____________)~c8d580.md) instead.

## See Also

### Creating a Property List

- [`CFPropertyListCreateWithData(_:_:_:_:_:)`](cfpropertylistcreatewithdata(__________)~5850e0.md) — Creates a property list from a given CFData object.
- [`CFPropertyListCreateWithStream(_:_:_:_:_:_:)`](cfpropertylistcreatewithstream(____________)~c8d580.md) — Create and return a property list with a CFReadStream input.
- [`CFPropertyListCreateDeepCopy(_:_:_:)`](cfpropertylistcreatedeepcopy(______)~e864f5.md) — Recursively creates a copy of a given property list.
- [`CFPropertyListCreateFromXMLData(_:_:_:_:)`](cfpropertylistcreatefromxmldata(________)~5ca43e.md) — Creates a property list using the specified XML or binary property list data. *(deprecated)*
