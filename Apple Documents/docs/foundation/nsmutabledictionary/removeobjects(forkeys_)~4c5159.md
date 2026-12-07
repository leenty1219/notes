---
title: "removeObjects(forKeys:)"
path: /documentation/foundation/nsmutabledictionary/removeobjects(forkeys:)
url: https://developer.apple.com/documentation/foundation/nsmutabledictionary/removeobjects(forkeys:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeObjects(forKeys:)

*Instance Method*

Removes from the dictionary entries specified by elements in a given array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeObjects(forKeys keyArray: [Any])
```

## Parameters

- `keyArray`: An array of objects specifying the keys to remove.

## Discussion

If a key in `keyArray` does not exist, the entry is ignored.

## See Also

### Removing Entries From a Mutable Dictionary

- [`removeObject(forKey:)`](removeobject(forkey_)~26fb62.md) — Removes a given key and its associated value from the dictionary.
- [`removeAllObjects()`](removeallobjects().md) — Empties the dictionary of its entries.
