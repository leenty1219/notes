---
title: "CFURLSetTemporaryResourcePropertyForKey(_:_:_:)"
path: /documentation/corefoundation/cfurlsettemporaryresourcepropertyforkey(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfurlsettemporaryresourcepropertyforkey(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFURLSetTemporaryResourcePropertyForKey(_:_:_:)

*Function*

Sets a temporary resource value on the URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFURLSetTemporaryResourcePropertyForKey(_ url: CFURL!, _ key: CFString!, _ propertyValue: CFTypeRef!)
```

## Parameters

- `url`: The URL.
- `key`: The key where the value should be stored. This key must be unique and must not conflict with any system-defined keys. Reverse-domain-name notation is recommended.
- `propertyValue`: The value to store.

## Discussion

Your app can use a temporary resource value to temporarily store a value for an app-defined resource value key in memory without modifying the actual resource that the URL represents. Once set, you can copy the temporary resource value from the URL object just as you would copy system-defined keys—by calling [`CFURLCopyResourcePropertyForKey(_:_:_:_:)`](cfurlcopyresourcepropertyforkey(________)~85fad0.md) or [`CFURLCopyResourcePropertiesForKeys(_:_:_:)`](cfurlcopyresourcepropertiesforkeys(______)~22ccce.md).

Your app can remove a temporary resource value from the URL object by calling [`CFURLClearResourcePropertyCacheForKey(_:_:)`](cfurlclearresourcepropertycacheforkey(____)~3ce9dc.md) or [`CFURLClearResourcePropertyCache(_:)`](cfurlclearresourcepropertycache(__)~af995f.md) (to remove all temporary values).

This method is applicable only to URLs for file system resources.

## See Also

### Getting and Setting File System Resource Properties

- [`CFURLClearResourcePropertyCache(_:)`](cfurlclearresourcepropertycache(__)~af995f.md) — Removes all cached resource values and temporary resource values from the URL object.
- [`CFURLClearResourcePropertyCacheForKey(_:_:)`](cfurlclearresourcepropertycacheforkey(____)~3ce9dc.md) — Removes the cached resource value identified by a given key from the URL object.
- [`CFURLCopyResourcePropertiesForKeys(_:_:_:)`](cfurlcopyresourcepropertiesforkeys(______)~22ccce.md) — Returns the resource values for the properties identified by specified array of keys.
- [`CFURLCopyResourcePropertyForKey(_:_:_:_:)`](cfurlcopyresourcepropertyforkey(________)~85fad0.md) — Returns the value of a given resource property of a given URL.
- [`CFURLCreateResourcePropertiesForKeysFromBookmarkData(_:_:_:)`](cfurlcreateresourcepropertiesforkeysfrombookmarkdata(______)~6d1834.md) — Returns the resource values for properties identified by a specified array of keys contained in specified bookmark data.
- [`CFURLCreateResourcePropertyForKeyFromBookmarkData(_:_:_:)`](cfurlcreateresourcepropertyforkeyfrombookmarkdata(______)~e4b178.md) — Returns the value of a resource property from specified bookmark data.
- [`CFURLSetResourcePropertiesForKeys(_:_:_:)`](cfurlsetresourcepropertiesforkeys(______)~c5544f.md) — Sets the URL’s resource properties for a given set of keys to a given set of values.
- [`CFURLSetResourcePropertyForKey(_:_:_:_:)`](cfurlsetresourcepropertyforkey(________)~6e0bf8.md) — Sets the URL’s resource property for a given key to a given value.
