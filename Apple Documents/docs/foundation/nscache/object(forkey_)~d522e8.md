---
title: "object(forKey:)"
path: /documentation/foundation/nscache/object(forkey:)
url: https://developer.apple.com/documentation/foundation/nscache/object(forkey:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# object(forKey:)

*Instance Method*

Returns the value associated with a given key.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func object(forKey key: KeyType) -> ObjectType?
```

## Parameters

- `key`: An object identifying the value.

## Return Value

The value associated with `key`, or `nil` if no value is associated with `key`.

## See Also

### Related Documentation

- [`removeObject(forKey:)`](removeobject(forkey_)~26fb62.md) — Removes the value of the specified key in the cache.
- [`setObject(_:forKey:cost:)`](setobject(__forkey_cost_)~48b7ae.md) — Sets the value of the specified key in the cache, and associates the key-value pair with the specified cost.
- [`setObject(_:forKey:)`](setobject(__forkey_)~4e79f7.md) — Sets the value of the specified key in the cache.
