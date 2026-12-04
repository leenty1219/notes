---
title: "removeAllCachedResourceValues()"
path: /documentation/foundation/nsurl/removeallcachedresourcevalues()
url: https://developer.apple.com/documentation/foundation/nsurl/removeallcachedresourcevalues()
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeAllCachedResourceValues()

*Instance Method*

Removes all cached resource values and temporary resource values from the URL object.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeAllCachedResourceValues()
```

## Discussion

This method is applicable only to URLs that represent file system resources.

> **Note**
>
>  The caching behavior of the `NSURL` and `CFURL` APIs differ. For `NSURL`, all cached values (not temporary values) are automatically removed after each pass through the run loop. You only need to call the [`removeCachedResourceValue(forKey:)`](removecachedresourcevalue(forkey_)~ee9db7.md) method when you want to clear the cache within a single execution of the run loop. The `CFURL` functions, on the other hand, do not automatically clear cached resource values. The client has complete control over the cache lifetimes, and you must use [`CFURLClearResourcePropertyCacheForKey(_:_:)`](../../corefoundation/cfurlclearresourcepropertycacheforkey(____)~3ce9dc.md) or [`CFURLClearResourcePropertyCache(_:)`](../../corefoundation/cfurlclearresourcepropertycache(__)~af995f.md) to clear cached resource values.

## See Also

### Accessing Resource Values

- [`resourceValues(forKeys:)`](resourcevalues(forkeys_)~816584.md) — Returns the resource values for the properties identified by specified array of keys.
- [`getResourceValue(_:forKey:)`](getresourcevalue(__forkey_)~a91fc1.md) — Returns the value of the resource property for the specified key.
- [`setResourceValue(_:forKey:)`](setresourcevalue(__forkey_)~865dfd.md) — Sets the URL’s resource property for a given key to a given value.
- [`setResourceValues(_:)`](setresourcevalues(__)~c85199.md) — Sets the URL’s resource properties for a given set of keys to a given set of values.
- [`removeCachedResourceValue(forKey:)`](removecachedresourcevalue(forkey_)~ee9db7.md) — Removes the cached resource value identified by a given key from the URL object.
- [`setTemporaryResourceValue(_:forKey:)`](settemporaryresourcevalue(__forkey_)~aa5371.md) — Sets a temporary resource value on the URL object.
- [`URLResourceKey`](../urlresourcekey.md) — Keys that apply to file system URLs.
