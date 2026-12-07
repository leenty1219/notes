---
title: "propertyCache"
path: /documentation/coredata/nsatomicstorecachenode/propertycache
url: https://developer.apple.com/documentation/coredata/nsatomicstorecachenode/propertycache
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# propertyCache

*Instance Property*

The property cache dictionary of the node.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var propertyCache: NSMutableDictionary? { get set }
```

## Discussion

This dictionary is used by [`value(forKey:)`](value(forkey_)~1e7783.md) and [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) for property values. This property is `nil` unless it has been explicitly set or non-`nil` values have been set for keys using [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md).

## See Also

### Managing Node Data

- [`objectID`](objectid.md) — The managed object ID of the node.
- [`value(forKey:)`](value(forkey_)~1e7783.md) — Returns the value for a given key.
- [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) — Sets the value for the given key.
