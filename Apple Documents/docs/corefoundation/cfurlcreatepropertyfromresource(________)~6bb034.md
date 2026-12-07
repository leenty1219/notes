---
title: "CFURLCreatePropertyFromResource(_:_:_:_:)"
path: /documentation/corefoundation/cfurlcreatepropertyfromresource(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlcreatepropertyfromresource(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# CFURLCreatePropertyFromResource(_:_:_:_:)

*Function*

Returns a given property specified by a given URL and property string.

**Availability:** iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func CFURLCreatePropertyFromResource(_ alloc: CFAllocator!, _ url: CFURL!, _ property: CFString!, _ errorCode: UnsafeMutablePointer<Int32>!) -> CFTypeRef!
```

## Parameters

- `alloc`: The allocator to use to to allocate memory for the new `CFType` object for the requested property. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `url`: The `CFURL` object referring to the resource whose properties are loaded.
- `property`: The name of the property you wish to load. Pass one of the provided string constants indicating the property. See [File URL Properties](file-url-properties.md) and [HTTP URL Properties](http-url-properties.md) for the list of available properties.
- `errorCode`: On return, `0` if successful, otherwise an error code indicating the nature of the problem. See [`CFURLError`](cfurlerror.md) for a list of possible error codes.

## Return Value

If successful, the requested property as a `CFType` object, `NULL` otherwise. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

This is a convenience function for retrieving individual property values which calls through to [`CFURLCreateDataAndPropertiesFromResource(_:_:_:_:_:_:)`](cfurlcreatedataandpropertiesfromresource(____________)~d1f029.md).

## See Also

### Core Foundation URL Access Utilities Miscellaneous Functions

- [`CFURLCreateDataAndPropertiesFromResource(_:_:_:_:_:_:)`](cfurlcreatedataandpropertiesfromresource(____________)~d1f029.md) — Loads the data and properties referred to by a given URL. *(deprecated)*
- [`CFURLDestroyResource(_:_:)`](cfurldestroyresource(____)~6abb35.md) — Destroys a resource indicated by a given URL. *(deprecated)*
- [`CFURLWriteDataAndPropertiesToResource(_:_:_:_:)`](cfurlwritedataandpropertiestoresource(________)~bfb25b.md) — Writes the given data and properties to a given URL. *(deprecated)*
