---
title: "addEntries(from:)"
path: /documentation/foundation/nsmutabledictionary/addentries(from:)
url: https://developer.apple.com/documentation/foundation/nsmutabledictionary/addentries(from:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addEntries(from:)

*Instance Method*

Adds to the receiving dictionary the entries from another dictionary.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func addEntries(from otherDictionary: [AnyHashable : Any])
```

## Parameters

- `otherDictionary`: The dictionary from which to add entries

## Discussion

Each value object from `otherDictionary` is sent a [`retain`](../../objectivec/nsobject-c.protocol/retain.md) message before being added to the receiving dictionary. In contrast, each key object is copied (using [`copy(with:)`](../nscopying/copy(with_)~ded7d4.md)—keys must conform to the `NSCopying` protocol), and the copy is added to the receiving dictionary.

If both dictionaries contain the same key, the receiving dictionary’s previous value object for that key is sent a `release` message, and the new value object takes its place.

## See Also

### Adding Entries to a Mutable Dictionary

- [`setObject(_:forKey:)`](setobject(__forkey_)~4e79f7.md) — Adds a given key-value pair to the dictionary.
- [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) — Adds a given key-value pair to the dictionary.
- [`setDictionary(_:)`](setdictionary(__)~9d289b.md) — Sets the contents of the receiving dictionary to entries in a given dictionary.
