---
title: "CFURLCreateDataAndPropertiesFromResource(_:_:_:_:_:_:)"
path: /documentation/corefoundation/cfurlcreatedataandpropertiesfromresource(_:_:_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlcreatedataandpropertiesfromresource(_:_:_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# CFURLCreateDataAndPropertiesFromResource(_:_:_:_:_:_:)

*Function*

Loads the data and properties referred to by a given URL.

**Availability:** iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func CFURLCreateDataAndPropertiesFromResource(_ alloc: CFAllocator!, _ url: CFURL!, _ resourceData: UnsafeMutablePointer<Unmanaged<CFData>?>!, _ properties: UnsafeMutablePointer<Unmanaged<CFDictionary>?>!, _ desiredProperties: CFArray!, _ errorCode: UnsafeMutablePointer<Int32>!) -> Bool
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new `CFData` and `CFDictionary` objects returned in `resourceData` and `properties`. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `url`: The URL referring to the data and/or properties you wish to load.
- `resourceData`: On return, contains a `CFData` object containing the data referred to by `url`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).
- `properties`: On return, a pointer to a `CFDictionary` object containing the resource properties referred to by `url`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).
- `desiredProperties`: A list of the properties you wish to obtain and return in `properties`. See [File URL Properties](file-url-properties.md) and [HTTP URL Properties](http-url-properties.md) for the list of available properties.
- `errorCode`: `0` if successful, otherwise an error code indicating the nature of the problem. See [`CFURLError`](cfurlerror.md) for a list of possible error codes.

## Return Value

`true` if successful, `false` otherwise.

## Discussion

If you are interested in loading only the resource data or the resource’s properties, pass `NULL` for the one you don’t want. If `properties` is non-`NULL` and `desiredProperties` is `NULL` then all properties are fetched. Note that as much work as possible is done even if `false` is returned. For instance, if one property is not available, the others are fetched anyway. This function is intended for convenience, not performance.

## See Also

### Core Foundation URL Access Utilities Miscellaneous Functions

- [`CFURLCreatePropertyFromResource(_:_:_:_:)`](cfurlcreatepropertyfromresource(________)~6bb034.md) — Returns a given property specified by a given URL and property string. *(deprecated)*
- [`CFURLDestroyResource(_:_:)`](cfurldestroyresource(____)~6abb35.md) — Destroys a resource indicated by a given URL. *(deprecated)*
- [`CFURLWriteDataAndPropertiesToResource(_:_:_:_:)`](cfurlwritedataandpropertiestoresource(________)~bfb25b.md) — Writes the given data and properties to a given URL. *(deprecated)*
