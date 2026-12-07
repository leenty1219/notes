---
title: "value(forKey:)"
path: /documentation/foundation/nsdictionary/value(forkey:)
url: https://developer.apple.com/documentation/foundation/nsdictionary/value(forkey:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# value(forKey:)

*Instance Method*

Returns the value associated with a given key.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func value(forKey key: String) -> Any?
```

## Parameters

- `key`: The key for which to return the corresponding value. Note that when using key-value coding, the key must be a string (see [Accessing Object Properties](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueCoding/BasicPrinciples.html#//apple_ref/doc/uid/20002170)).

## Return Value

The value associated with `key`.

## Discussion

If `key` does not start with “`@`”, invokes [`object(forKey:)`](object(forkey_)~d522e8.md). If `key` does start with “`@`”, strips the “@” and invokes `[super valueForKey:]` with the rest of the key.

## See Also

### Related Documentation

- [`setValue(_:forKey:)`](../nsmutabledictionary/setvalue(__forkey_)~d0d7c8.md) — Adds a given key-value pair to the dictionary.

### Accessing Keys and Values

- [`allKeys`](allkeys.md) — A new array containing the dictionary’s keys, or an empty array if the dictionary has no entries.
- [`allKeys(for:)`](allkeys(for_)~c32175.md) — Returns a new array containing the keys corresponding to all occurrences of a given object in the dictionary.
- [`allValues`](allvalues.md) — A new array containing the dictionary’s values, or an empty array if the dictionary has no entries.
- [`objects(forKeys:notFoundMarker:)`](objects(forkeys_notfoundmarker_)~b91f72.md) — Returns as a static array the set of objects from the dictionary that corresponds to the specified keys.
- [`object(forKey:)`](object(forkey_)~d522e8.md) — Returns the value associated with a given key.
- [`subscript(_:)`](subscript(__)-52n56~f9cfd7.md) — Returns the value associated with a given key.
- [`subscript(_:)`](subscript(__)-1bt1b~466e7a.md) — Accesses the value associated with a given key.
