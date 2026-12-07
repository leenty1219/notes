---
title: "setDictionary(_:)"
path: /documentation/foundation/nsmutabledictionary/setdictionary(_:)
url: https://developer.apple.com/documentation/foundation/nsmutabledictionary/setdictionary(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setDictionary(_:)

*Instance Method*

Sets the contents of the receiving dictionary to entries in a given dictionary.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setDictionary(_ otherDictionary: [AnyHashable : Any])
```

## Parameters

- `otherDictionary`: A dictionary containing the new entries.

## Discussion

All entries are removed from the receiving dictionary (with [`removeAllObjects()`](removeallobjects().md)), then each entry from `otherDictionary` added into the receiving dictionary.

## See Also

### Adding Entries to a Mutable Dictionary

- [`setObject(_:forKey:)`](setobject(__forkey_)~4e79f7.md) — Adds a given key-value pair to the dictionary.
- [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) — Adds a given key-value pair to the dictionary.
- [`addEntries(from:)`](addentries(from_)~9a040f.md) — Adds to the receiving dictionary the entries from another dictionary.
