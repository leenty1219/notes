---
title: "removeAllObjects()"
path: /documentation/foundation/nsmutabledictionary/removeallobjects()
url: https://developer.apple.com/documentation/foundation/nsmutabledictionary/removeallobjects()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeAllObjects()

*Instance Method*

Empties the dictionary of its entries.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeAllObjects()
```

## Discussion

Each key and corresponding value object is sent a [`release`](../../objectivec/nsobject-c.protocol/release.md) message.

## See Also

### Removing Entries From a Mutable Dictionary

- [`removeObject(forKey:)`](removeobject(forkey_)~26fb62.md) — Removes a given key and its associated value from the dictionary.
- [`removeObjects(forKeys:)`](removeobjects(forkeys_)~4c5159.md) — Removes from the dictionary entries specified by elements in a given array.
