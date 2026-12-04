---
title: "CFURLCreateResourcePropertiesForKeysFromBookmarkData(_:_:_:)"
path: /documentation/corefoundation/cfurlcreateresourcepropertiesforkeysfrombookmarkdata(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlcreateresourcepropertiesforkeysfrombookmarkdata(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFURLCreateResourcePropertiesForKeysFromBookmarkData(_:_:_:)

*Function*

Returns the resource values for properties identified by a specified array of keys contained in specified bookmark data.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFURLCreateResourcePropertiesForKeysFromBookmarkData(_ allocator: CFAllocator!, _ resourcePropertiesToReturn: CFArray!, _ bookmark: CFData!) -> Unmanaged<CFDictionary>!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new `CFURL` object. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `resourcePropertiesToReturn`: An array of names of URL resource properties. See [Common File System Resource Keys](common-file-system-resource-keys.md) for a list of possible keys.
- `bookmark`: The bookmark data the resource values are derived from.

## Return Value

A dictionary of the requested resource values contained in `bookmarkData`.

## Discussion

This function does not attempt to resolve the bookmark data or perform I/O.

## See Also

### Getting and Setting File System Resource Properties

- [`CFURLClearResourcePropertyCache(_:)`](cfurlclearresourcepropertycache(__)~af995f.md) — Removes all cached resource values and temporary resource values from the URL object.
- [`CFURLClearResourcePropertyCacheForKey(_:_:)`](cfurlclearresourcepropertycacheforkey(____)~3ce9dc.md) — Removes the cached resource value identified by a given key from the URL object.
- [`CFURLCopyResourcePropertiesForKeys(_:_:_:)`](cfurlcopyresourcepropertiesforkeys(______)~22ccce.md) — Returns the resource values for the properties identified by specified array of keys.
- [`CFURLCopyResourcePropertyForKey(_:_:_:_:)`](cfurlcopyresourcepropertyforkey(________)~85fad0.md) — Returns the value of a given resource property of a given URL.
- [`CFURLCreateResourcePropertyForKeyFromBookmarkData(_:_:_:)`](cfurlcreateresourcepropertyforkeyfrombookmarkdata(______)~e4b178.md) — Returns the value of a resource property from specified bookmark data.
- [`CFURLSetResourcePropertiesForKeys(_:_:_:)`](cfurlsetresourcepropertiesforkeys(______)~c5544f.md) — Sets the URL’s resource properties for a given set of keys to a given set of values.
- [`CFURLSetResourcePropertyForKey(_:_:_:_:)`](cfurlsetresourcepropertyforkey(________)~6e0bf8.md) — Sets the URL’s resource property for a given key to a given value.
- [`CFURLSetTemporaryResourcePropertyForKey(_:_:_:)`](cfurlsettemporaryresourcepropertyforkey(______)~96f13b.md) — Sets a temporary resource value on the URL.
