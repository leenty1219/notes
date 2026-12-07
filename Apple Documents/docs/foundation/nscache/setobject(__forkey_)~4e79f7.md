---
title: "setObject(_:forKey:)"
path: /documentation/foundation/nscache/setobject(_:forkey:)
url: https://developer.apple.com/documentation/foundation/nscache/setobject(_:forkey:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setObject(_:forKey:)

*Instance Method*

Sets the value of the specified key in the cache.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setObject(_ obj: ObjectType, forKey key: KeyType)
```

## Parameters

- `obj`: The object to be stored in the cache.
- `key`: The key with which to associate the value.

## Discussion

Unlike an `NSMutableDictionary` object, a cache does not copy the key objects that are put into it.

## See Also

### Adding and Removing Cached Values

- [`setObject(_:forKey:cost:)`](setobject(__forkey_cost_)~48b7ae.md) — Sets the value of the specified key in the cache, and associates the key-value pair with the specified cost.
- [`removeObject(forKey:)`](removeobject(forkey_)~26fb62.md) — Removes the value of the specified key in the cache.
- [`removeAllObjects()`](removeallobjects().md) — Empties the cache.
