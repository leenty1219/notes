---
title: "CFURLClearResourcePropertyCache(_:)"
path: /documentation/corefoundation/cfurlclearresourcepropertycache(_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlclearresourcepropertycache(_:)
kind: func
module: Core Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFURLClearResourcePropertyCache(_:)

*Function*

Removes all cached resource values and temporary resource values from the URL object.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFURLClearResourcePropertyCache(_ url: CFURL!)
```

## Parameters

- `url`: The URL.

## Discussion

This method is applicable only to URLs that represent file system resources.

> **Note**
>
>  The caching behavior of the `NSURL` and `CFURL` APIs differ. For `NSURL`, all cached values (not temporary values) are automatically removed after each pass through the run loop. You only need to call the [`CFURL`](cfurl.md) method when you want to clear the cache within a single execution of the run loop. The `CFURL` functions, on the other hand, do not automatically clear cached resource values. The client has complete control over the cache lifetimes, and you must use [`CFURLClearResourcePropertyCacheForKey(_:_:)`](cfurlclearresourcepropertycacheforkey(____)~3ce9dc.md) or [`CFURLClearResourcePropertyCache(_:)`](cfurlclearresourcepropertycache(__)~af995f.md) to clear cached resource values.

## See Also

### Getting and Setting File System Resource Properties

- [`CFURLClearResourcePropertyCacheForKey(_:_:)`](cfurlclearresourcepropertycacheforkey(____)~3ce9dc.md) — Removes the cached resource value identified by a given key from the URL object.
- [`CFURLCopyResourcePropertiesForKeys(_:_:_:)`](cfurlcopyresourcepropertiesforkeys(______)~22ccce.md) — Returns the resource values for the properties identified by specified array of keys.
- [`CFURLCopyResourcePropertyForKey(_:_:_:_:)`](cfurlcopyresourcepropertyforkey(________)~85fad0.md) — Returns the value of a given resource property of a given URL.
- [`CFURLCreateResourcePropertiesForKeysFromBookmarkData(_:_:_:)`](cfurlcreateresourcepropertiesforkeysfrombookmarkdata(______)~6d1834.md) — Returns the resource values for properties identified by a specified array of keys contained in specified bookmark data.
- [`CFURLCreateResourcePropertyForKeyFromBookmarkData(_:_:_:)`](cfurlcreateresourcepropertyforkeyfrombookmarkdata(______)~e4b178.md) — Returns the value of a resource property from specified bookmark data.
- [`CFURLSetResourcePropertiesForKeys(_:_:_:)`](cfurlsetresourcepropertiesforkeys(______)~c5544f.md) — Sets the URL’s resource properties for a given set of keys to a given set of values.
- [`CFURLSetResourcePropertyForKey(_:_:_:_:)`](cfurlsetresourcepropertyforkey(________)~6e0bf8.md) — Sets the URL’s resource property for a given key to a given value.
- [`CFURLSetTemporaryResourcePropertyForKey(_:_:_:)`](cfurlsettemporaryresourcepropertyforkey(______)~96f13b.md) — Sets a temporary resource value on the URL.
