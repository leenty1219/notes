---
title: "allValues"
path: /documentation/foundation/nsdictionary/allvalues
url: https://developer.apple.com/documentation/foundation/nsdictionary/allvalues
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# allValues

*Instance Property*

A new array containing the dictionary’s values, or an empty array if the dictionary has no entries.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var allValues: [Any] { get }
```

## Discussion

The order of the values in the array isn’t defined.

## See Also

### Accessing Keys and Values

- [`allKeys`](allkeys.md) — A new array containing the dictionary’s keys, or an empty array if the dictionary has no entries.
- [`allKeys(for:)`](allkeys(for_)~c32175.md) — Returns a new array containing the keys corresponding to all occurrences of a given object in the dictionary.
- [`value(forKey:)`](value(forkey_)~1e7783.md) — Returns the value associated with a given key.
- [`objects(forKeys:notFoundMarker:)`](objects(forkeys_notfoundmarker_)~b91f72.md) — Returns as a static array the set of objects from the dictionary that corresponds to the specified keys.
- [`object(forKey:)`](object(forkey_)~d522e8.md) — Returns the value associated with a given key.
- [`subscript(_:)`](subscript(__)-52n56~f9cfd7.md) — Returns the value associated with a given key.
- [`subscript(_:)`](subscript(__)-1bt1b~466e7a.md) — Accesses the value associated with a given key.
