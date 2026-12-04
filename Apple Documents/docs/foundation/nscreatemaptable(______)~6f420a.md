---
title: "NSCreateMapTable(_:_:_:)"
path: /documentation/foundation/nscreatemaptable(_:_:_:)
url: https://developer.apple.com/documentation/foundation/nscreatemaptable(_:_:_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSCreateMapTable(_:_:_:)

*Function*

Creates a new map table in the default zone.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSCreateMapTable(_ keyCallBacks: NSMapTableKeyCallBacks, _ valueCallBacks: NSMapTableValueCallBacks, _ capacity: Int) -> NSMapTable<AnyObject, AnyObject>
```

## Discussion

Creates and returns a pointer to an `NSMapTable` structure in the default zone; the table’s size is dependent on (but generally not equal to) `capacity`. If `capacity` is 0, a small map table is created. The [`NSMapTableKeyCallBacks`](nsmaptablekeycallbacks.md) arguments are structures that are very similar to the callback structure used by [`NSCreateHashTable(_:_:)`](nscreatehashtable(____)~65a203.md)—they have the same defaults as documented for that function.

## See Also

### Related Documentation

- [`NSCreateMapTableWithZone(_:_:_:_:)`](nscreatemaptablewithzone(________)~c19682.md) — Creates a new map table in the specified zone.
- [`NSCopyMapTableWithZone(_:_:)`](nscopymaptablewithzone(____)~d64d4c.md) — Performs a shallow copy of the specified map table.

### Functions

- [`NSAllMapTableKeys(_:)`](nsallmaptablekeys(__)~a5979f.md) — Returns all of the keys in the specified map table.
- [`NSAllMapTableValues(_:)`](nsallmaptablevalues(__)~fc4ef8.md) — Returns all of the values in the specified table.
- [`NSCompareMapTables(_:_:)`](nscomparemaptables(____)~c0eac8.md) — Compares the elements of two map tables for equality.
- [`NSCopyMapTableWithZone(_:_:)`](nscopymaptablewithzone(____)~d64d4c.md) — Performs a shallow copy of the specified map table.
- [`NSCountMapTable(_:)`](nscountmaptable(__)~cc3586.md) — Returns the number of elements in a map table.
- [`NSCreateMapTableWithZone(_:_:_:_:)`](nscreatemaptablewithzone(________)~c19682.md) — Creates a new map table in the specified zone.
- [`NSEndMapTableEnumeration(_:)`](nsendmaptableenumeration(__)~7f6800.md) — Used when finished with an enumerator.
- [`NSEnumerateMapTable(_:)`](nsenumeratemaptable(__)~7cf375.md) — Creates an enumerator for the specified map table.
- [`NSFreeMapTable(_:)`](nsfreemaptable(__)~766f97.md) — Deletes the specified map table.
- [`NSMapGet(_:_:)`](nsmapget(____)~b0ffd4.md) — Returns a map table value for the specified key.
- [`NSMapInsert(_:_:_:)`](nsmapinsert(______)~040fac.md) — Inserts a key-value pair into the specified table.
- [`NSMapInsertIfAbsent(_:_:_:)`](nsmapinsertifabsent(______)~6a7150.md) — Inserts a key-value pair into the specified table.
- [`NSMapInsertKnownAbsent(_:_:_:)`](nsmapinsertknownabsent(______)~11ed57.md) — Inserts a key-value pair into the specified table if the pair had not been previously added.
- [`NSMapMember(_:_:_:_:)`](nsmapmember(________)~ae92f6.md) — Indicates whether a given table contains a given key.
- [`NSMapRemove(_:_:)`](nsmapremove(____)~be80e7.md) — Removes a key and corresponding value from the specified table.
