---
title: "setValue(_:forKey:)"
path: /documentation/coredata/nsatomicstorecachenode/setvalue(_:forkey:)
url: https://developer.apple.com/documentation/coredata/nsatomicstorecachenode/setvalue(_:forkey:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# setValue(_:forKey:)

*Instance Method*

Sets the value for the given key.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func setValue(_ value: Any?, forKey key: String)
```

## Parameters

- `value`: The value for the property identified by `key`.
- `key`: The name of a property.

## Discussion

The default implementation forwards the request to the [`propertyCache`](propertycache.md) dictionary if `key` matches a property name of the entity for this cache node. If `key` does not represent a property, the standard [`setValue(_:forKey:)`](../../objectivec/nsobject-swift.class/setvalue(__forkey_)~d0d7c8.md) implementation is used.

## See Also

### Managing Node Data

- [`objectID`](objectid.md) — The managed object ID of the node.
- [`propertyCache`](propertycache.md) — The property cache dictionary of the node.
- [`value(forKey:)`](value(forkey_)~1e7783.md) — Returns the value for a given key.
