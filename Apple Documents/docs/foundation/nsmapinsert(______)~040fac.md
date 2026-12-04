---
title: "NSMapInsert(_:_:_:)"
path: /documentation/foundation/nsmapinsert(_:_:_:)
url: https://developer.apple.com/documentation/foundation/nsmapinsert(_:_:_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMapInsert(_:_:_:)

*Function*

Inserts a key-value pair into the specified table.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSMapInsert(_ table: NSMapTable<AnyObject, AnyObject>, _ key: UnsafeRawPointer?, _ value: UnsafeRawPointer?)
```

## Discussion

Inserts `key` and `value` into `table`. If `key` matches a key already in `table`, `value` is retained and the previous value is released, using the `retain` and `release` callback functions that were specified when the table was created. Raises `NSInvalidArgumentException` if `key` is equal to the `notAKeyMarker` field of the table’s [`NSMapTableKeyCallBacks`](nsmaptablekeycallbacks.md) structure.

## See Also

### Related Documentation

- [`NSMapInsertIfAbsent(_:_:_:)`](nsmapinsertifabsent(______)~6a7150.md) — Inserts a key-value pair into the specified table.
- [`NSMapRemove(_:_:)`](nsmapremove(____)~be80e7.md) — Removes a key and corresponding value from the specified table.
- [`NSMapInsertKnownAbsent(_:_:_:)`](nsmapinsertknownabsent(______)~11ed57.md) — Inserts a key-value pair into the specified table if the pair had not been previously added.

### Functions

- [`NSAllMapTableKeys(_:)`](nsallmaptablekeys(__)~a5979f.md) — Returns all of the keys in the specified map table.
- [`NSAllMapTableValues(_:)`](nsallmaptablevalues(__)~fc4ef8.md) — Returns all of the values in the specified table.
- [`NSCompareMapTables(_:_:)`](nscomparemaptables(____)~c0eac8.md) — Compares the elements of two map tables for equality.
- [`NSCopyMapTableWithZone(_:_:)`](nscopymaptablewithzone(____)~d64d4c.md) — Performs a shallow copy of the specified map table.
- [`NSCountMapTable(_:)`](nscountmaptable(__)~cc3586.md) — Returns the number of elements in a map table.
- [`NSCreateMapTable(_:_:_:)`](nscreatemaptable(______)~6f420a.md) — Creates a new map table in the default zone.
- [`NSCreateMapTableWithZone(_:_:_:_:)`](nscreatemaptablewithzone(________)~c19682.md) — Creates a new map table in the specified zone.
- [`NSEndMapTableEnumeration(_:)`](nsendmaptableenumeration(__)~7f6800.md) — Used when finished with an enumerator.
- [`NSEnumerateMapTable(_:)`](nsenumeratemaptable(__)~7cf375.md) — Creates an enumerator for the specified map table.
- [`NSFreeMapTable(_:)`](nsfreemaptable(__)~766f97.md) — Deletes the specified map table.
- [`NSMapGet(_:_:)`](nsmapget(____)~b0ffd4.md) — Returns a map table value for the specified key.
- [`NSMapInsertIfAbsent(_:_:_:)`](nsmapinsertifabsent(______)~6a7150.md) — Inserts a key-value pair into the specified table.
- [`NSMapInsertKnownAbsent(_:_:_:)`](nsmapinsertknownabsent(______)~11ed57.md) — Inserts a key-value pair into the specified table if the pair had not been previously added.
- [`NSMapMember(_:_:_:_:)`](nsmapmember(________)~ae92f6.md) — Indicates whether a given table contains a given key.
- [`NSMapRemove(_:_:)`](nsmapremove(____)~be80e7.md) — Removes a key and corresponding value from the specified table.
