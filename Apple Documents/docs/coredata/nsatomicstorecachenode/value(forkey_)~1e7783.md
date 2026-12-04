---
title: "value(forKey:)"
path: /documentation/coredata/nsatomicstorecachenode/value(forkey:)
url: https://developer.apple.com/documentation/coredata/nsatomicstorecachenode/value(forkey:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# value(forKey:)

*Instance Method*

Returns the value for a given key.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func value(forKey key: String) -> Any?
```

## Parameters

- `key`: The name of a property.

## Return Value

The value for the property named `key`. For an attribute, the return value is an instance of an attribute type supported by Core Data (see [`NSAttributeDescription`](../nsattributedescription.md)); for a to-one relationship, the return value must be another cache node instance; for a to-many relationship, the return value must be an collection of the related cache nodes.

## Discussion

The default implementation forwards the request to the [`propertyCache`](propertycache.md) dictionary if `key` matches a property name of the entity for the cache node. If `key` does not represent a property, the standard [`value(forKey:)`](../../objectivec/nsobject-swift.class/value(forkey_)~1e7783.md) implementation is used.

## See Also

### Managing Node Data

- [`objectID`](objectid.md) — The managed object ID of the node.
- [`propertyCache`](propertycache.md) — The property cache dictionary of the node.
- [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) — Sets the value for the given key.
