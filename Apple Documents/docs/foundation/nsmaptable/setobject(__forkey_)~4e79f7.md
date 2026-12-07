---
title: "setObject(_:forKey:)"
path: /documentation/foundation/nsmaptable/setobject(_:forkey:)
url: https://developer.apple.com/documentation/foundation/nsmaptable/setobject(_:forkey:)
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setObject(_:forKey:)

*Instance Method*

Adds a given key-value pair to the map table.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setObject(_ anObject: ObjectType?, forKey aKey: KeyType?)
```

## Parameters

- `anObject`: The value for `aKey`.
- `aKey`: The key for `anObject`.

## See Also

### Manipulating Content

- [`removeObject(forKey:)`](removeobject(forkey_)~26fb62.md) — Removes a given key and its associated value from the map table.
- [`removeAllObjects()`](removeallobjects().md) — Empties the map table of its entries.
