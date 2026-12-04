---
title: "setValue(_:forKey:)"
path: /documentation/foundation/nsmutabledictionary/setvalue(_:forkey:)
url: https://developer.apple.com/documentation/foundation/nsmutabledictionary/setvalue(_:forkey:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setValue(_:forKey:)

*Instance Method*

Adds a given key-value pair to the dictionary.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setValue(_ value: Any?, forKey key: String)
```

## Parameters

- `value`: The value for `key`.
- `key`: The key for `value`. Note that when using key-value coding, the key must be a string (see [Accessing Object Properties](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueCoding/BasicPrinciples.html#//apple_ref/doc/uid/20002170)).

## Discussion

This method adds `value` and `key` to the dictionary using [`setObject(_:forKey:)`](setobject(__forkey_)~4e79f7.md), unless `value` is `nil` in which case the method instead attempts to remove `key` using [`removeObject(forKey:)`](removeobject(forkey_)~26fb62.md).

## See Also

### Related Documentation

- [`value(forKey:)`](../nsdictionary/value(forkey_)~1e7783.md) — Returns the value associated with a given key.

### Adding Entries to a Mutable Dictionary

- [`setObject(_:forKey:)`](setobject(__forkey_)~4e79f7.md) — Adds a given key-value pair to the dictionary.
- [`addEntries(from:)`](addentries(from_)~9a040f.md) — Adds to the receiving dictionary the entries from another dictionary.
- [`setDictionary(_:)`](setdictionary(__)~9d289b.md) — Sets the contents of the receiving dictionary to entries in a given dictionary.
