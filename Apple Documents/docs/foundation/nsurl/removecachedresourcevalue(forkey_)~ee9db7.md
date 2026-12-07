---
title: "removeCachedResourceValue(forKey:)"
path: /documentation/foundation/nsurl/removecachedresourcevalue(forkey:)
url: https://developer.apple.com/documentation/foundation/nsurl/removecachedresourcevalue(forkey:)
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeCachedResourceValue(forKey:)

*Instance Method*

Removes the cached resource value identified by a given key from the URL object.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeCachedResourceValue(forKey key: URLResourceKey)
```

## Parameters

- `key`: The resource value key whose cached values you want to remove.

## Discussion

Removing a cached resource value may remove other cached resource values because some resource values are cached as a set of values, and because some resource values depend on other resource values. (Temporary resource values have no dependencies.)

This method is currently applicable only to URLs for file system resources.

> **Note**
>
>  The caching behavior of the `NSURL` and `CFURL` APIs differ. For `NSURL`, all cached values (not temporary values) are automatically removed after each pass through the run loop. You only need to call the [`removeCachedResourceValue(forKey:)`](removecachedresourcevalue(forkey_)~ee9db7.md) method when you want to clear the cache within a single execution of the run loop. The `CFURL` functions, on the other hand, do not automatically clear cached resource values. The client has complete control over the cache lifetimes, and you must use [`CFURLClearResourcePropertyCacheForKey(_:_:)`](../../corefoundation/cfurlclearresourcepropertycacheforkey(____)~3ce9dc.md) or [`CFURLClearResourcePropertyCache(_:)`](../../corefoundation/cfurlclearresourcepropertycache(__)~af995f.md) to clear cached resource values.

## See Also

### Accessing Resource Values

- [`resourceValues(forKeys:)`](resourcevalues(forkeys_)~816584.md) — Returns the resource values for the properties identified by specified array of keys.
- [`getResourceValue(_:forKey:)`](getresourcevalue(__forkey_)~a91fc1.md) — Returns the value of the resource property for the specified key.
- [`setResourceValue(_:forKey:)`](setresourcevalue(__forkey_)~865dfd.md) — Sets the URL’s resource property for a given key to a given value.
- [`setResourceValues(_:)`](setresourcevalues(__)~c85199.md) — Sets the URL’s resource properties for a given set of keys to a given set of values.
- [`removeAllCachedResourceValues()`](removeallcachedresourcevalues().md) — Removes all cached resource values and temporary resource values from the URL object.
- [`setTemporaryResourceValue(_:forKey:)`](settemporaryresourcevalue(__forkey_)~aa5371.md) — Sets a temporary resource value on the URL object.
- [`URLResourceKey`](../urlresourcekey.md) — Keys that apply to file system URLs.
