---
title: "removeObject(forKey:)"
path: /documentation/foundation/nscache/removeobject(forkey:)
url: https://developer.apple.com/documentation/foundation/nscache/removeobject(forkey:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeObject(forKey:)

*Instance Method*

Removes the value of the specified key in the cache.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeObject(forKey key: KeyType)
```

## Parameters

- `key`: The key identifying the value to be removed.

## See Also

### Adding and Removing Cached Values

- [`setObject(_:forKey:)`](setobject(__forkey_)~4e79f7.md) — Sets the value of the specified key in the cache.
- [`setObject(_:forKey:cost:)`](setobject(__forkey_cost_)~48b7ae.md) — Sets the value of the specified key in the cache, and associates the key-value pair with the specified cost.
- [`removeAllObjects()`](removeallobjects().md) — Empties the cache.
