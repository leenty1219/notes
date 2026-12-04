---
title: "removeObject(forKey:)"
path: /documentation/foundation/nsmaptable/removeobject(forkey:)
url: https://developer.apple.com/documentation/foundation/nsmaptable/removeobject(forkey:)
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeObject(forKey:)

*Instance Method*

Removes a given key and its associated value from the map table.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeObject(forKey aKey: KeyType?)
```

## Parameters

- `aKey`: The key to remove.

## Discussion

Does nothing if `aKey` does not exist.

## See Also

### Manipulating Content

- [`setObject(_:forKey:)`](setobject(__forkey_)~4e79f7.md) — Adds a given key-value pair to the map table.
- [`removeAllObjects()`](removeallobjects().md) — Empties the map table of its entries.
