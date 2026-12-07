---
title: "objects(forKeys:notFoundMarker:)"
path: /documentation/foundation/nsdictionary/objects(forkeys:notfoundmarker:)
url: https://developer.apple.com/documentation/foundation/nsdictionary/objects(forkeys:notfoundmarker:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# objects(forKeys:notFoundMarker:)

*Instance Method*

Returns as a static array the set of objects from the dictionary that corresponds to the specified keys.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func objects(forKeys keys: [Any], notFoundMarker marker: Any) -> [Any]
```

## Parameters

- `keys`: An `NSArray` containing the keys for which to return corresponding values.
- `marker`: The marker object to place in the corresponding element of the returned array if an object isn’t found in the dictionary to correspond to a given key.

## Discussion

The objects in the returned array and the `keys` array have a one-for-one correspondence, so that the nthe object in the returned array corresponds to the nthe key in `keys`.

## See Also

### Accessing Keys and Values

- [`allKeys`](allkeys.md) — A new array containing the dictionary’s keys, or an empty array if the dictionary has no entries.
- [`allKeys(for:)`](allkeys(for_)~c32175.md) — Returns a new array containing the keys corresponding to all occurrences of a given object in the dictionary.
- [`allValues`](allvalues.md) — A new array containing the dictionary’s values, or an empty array if the dictionary has no entries.
- [`value(forKey:)`](value(forkey_)~1e7783.md) — Returns the value associated with a given key.
- [`object(forKey:)`](object(forkey_)~d522e8.md) — Returns the value associated with a given key.
- [`subscript(_:)`](subscript(__)-52n56~f9cfd7.md) — Returns the value associated with a given key.
- [`subscript(_:)`](subscript(__)-1bt1b~466e7a.md) — Accesses the value associated with a given key.
