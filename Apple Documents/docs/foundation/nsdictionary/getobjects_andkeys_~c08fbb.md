---
title: "getObjects:andKeys:"
path: /documentation/foundation/nsdictionary/getobjects:andkeys:
url: https://developer.apple.com/documentation/foundation/nsdictionary/getobjects:andkeys:
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13), tvOS 9.0+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 4.0)"
---

# getObjects:andKeys:

*Instance Method*

Returns by reference C arrays of the keys and values in the dictionary.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13), tvOS 9.0+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 4.0)

```occ
- (void) getObjects:(ObjectType[]) objects andKeys:(KeyType[]) keys;
```

## Parameters

- `objects`: Upon return, contains a C array of the values in the dictionary.
- `keys`: Upon return, contains a C array of the keys in the dictionary.

## Discussion

The elements in the returned array and the keys array have a one-for-one correspondence, so that the nth object in the returned array corresponds to the the key in keys.

## See Also

### Accessing Keys and Values

- [`allKeys`](allkeys.md) — A new array containing the dictionary’s keys, or an empty array if the dictionary has no entries.
- [`allKeys(for:)`](allkeys(for_)~c32175.md) — Returns a new array containing the keys corresponding to all occurrences of a given object in the dictionary.
- [`allValues`](allvalues.md) — A new array containing the dictionary’s values, or an empty array if the dictionary has no entries.
- [`value(forKey:)`](value(forkey_)~1e7783.md) — Returns the value associated with a given key.
- [`getObjects:andKeys:count:`](getobjects_andkeys_count_~03651e.md) — Returns by reference C arrays of the keys and values in the dictionary.
- [`objects(forKeys:notFoundMarker:)`](objects(forkeys_notfoundmarker_)~b91f72.md) — Returns as a static array the set of objects from the dictionary that corresponds to the specified keys.
- [`object(forKey:)`](object(forkey_)~d522e8.md) — Returns the value associated with a given key.
- [`subscript(_:)`](subscript(__)-52n56~f9cfd7.md) — Returns the value associated with a given key.
