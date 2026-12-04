---
title: "removeCachedResourceValue(forKey:)"
path: /documentation/foundation/url/removecachedresourcevalue(forkey:)
url: https://developer.apple.com/documentation/foundation/url/removecachedresourcevalue(forkey:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeCachedResourceValue(forKey:)

*Instance Method*

Removes the cached resource value identified by a given resource value key from the URL object.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
mutating func removeCachedResourceValue(forKey key: URLResourceKey)
```

## Discussion

Removing a cached resource value may remove other cached resource values because some resource values are cached as a set of values, and because some resource values depend on other resource values (temporary resource values have no dependencies). This method is currently applicable only to URLs for file system resources.

## See Also

### Accessing resource values

- [`resourceValues(forKeys:)`](resourcevalues(forkeys_)~816584.md) — Returns a collection of resource values identified by the given resource keys.
- [`setResourceValues(_:)`](setresourcevalues(__)~c85199.md) — Sets the resource value identified by a given resource key.
- [`removeAllCachedResourceValues()`](removeallcachedresourcevalues().md) — Removes all cached resource values and all temporary resource values from the URL object.
- [`setTemporaryResourceValue(_:forKey:)`](settemporaryresourcevalue(__forkey_)~aa5371.md) — Sets a temporary resource value on the URL object.
- [`URLResourceKey`](../urlresourcekey.md) — Keys that apply to file system URLs.
- [`URLResourceValues`](../urlresourcevalues.md) — The properties that the file system resources support.
