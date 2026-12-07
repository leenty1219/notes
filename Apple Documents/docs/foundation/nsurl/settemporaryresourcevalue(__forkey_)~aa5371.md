---
title: "setTemporaryResourceValue(_:forKey:)"
path: /documentation/foundation/nsurl/settemporaryresourcevalue(_:forkey:)
url: https://developer.apple.com/documentation/foundation/nsurl/settemporaryresourcevalue(_:forkey:)
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setTemporaryResourceValue(_:forKey:)

*Instance Method*

Sets a temporary resource value on the URL object.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setTemporaryResourceValue(_ value: (any Sendable)?, forKey key: URLResourceKey)
```

## Parameters

- `value`: The value to store.
- `key`: The key where the value should be stored. This key must be unique and must not conflict with any system-defined keys. Reverse-domain-name notation is recommended.

## Discussion

Your app can use a temporary resource value to temporarily store a value for an app-defined resource value key in memory without modifying the actual resource that the URL represents. Once set, you can copy the temporary resource value from the URL object just as you would copy system-defined keys—by calling [`getResourceValue(_:forKey:)`](getresourcevalue(__forkey_)~a91fc1.md) or [`resourceValues(forKeys:)`](resourcevalues(forkeys_)~816584.md).

Your app can remove a temporary resource value from the URL object by calling [`removeCachedResourceValue(forKey:)`](removecachedresourcevalue(forkey_)~ee9db7.md) or [`removeAllCachedResourceValues()`](removeallcachedresourcevalues().md) (to remove all temporary values).

This method is applicable only to URLs for file system resources.

## See Also

### Accessing Resource Values

- [`resourceValues(forKeys:)`](resourcevalues(forkeys_)~816584.md) — Returns the resource values for the properties identified by specified array of keys.
- [`getResourceValue(_:forKey:)`](getresourcevalue(__forkey_)~a91fc1.md) — Returns the value of the resource property for the specified key.
- [`setResourceValue(_:forKey:)`](setresourcevalue(__forkey_)~865dfd.md) — Sets the URL’s resource property for a given key to a given value.
- [`setResourceValues(_:)`](setresourcevalues(__)~c85199.md) — Sets the URL’s resource properties for a given set of keys to a given set of values.
- [`removeAllCachedResourceValues()`](removeallcachedresourcevalues().md) — Removes all cached resource values and temporary resource values from the URL object.
- [`removeCachedResourceValue(forKey:)`](removecachedresourcevalue(forkey_)~ee9db7.md) — Removes the cached resource value identified by a given key from the URL object.
- [`URLResourceKey`](../urlresourcekey.md) — Keys that apply to file system URLs.
