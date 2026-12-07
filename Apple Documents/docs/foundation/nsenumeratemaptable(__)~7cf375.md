---
title: "NSEnumerateMapTable(_:)"
path: /documentation/foundation/nsenumeratemaptable(_:)
url: https://developer.apple.com/documentation/foundation/nsenumeratemaptable(_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSEnumerateMapTable(_:)

*Function*

Creates an enumerator for the specified map table.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSEnumerateMapTable(_ table: NSMapTable<AnyObject, AnyObject>) -> NSMapEnumerator
```

## Parameters

- `table`: A reference to a map table structure.

## Return Value

An `NSMapEnumerator` structure that will cause successive key-value pairs of `table` to be visited each time this enumerator is passed to `NSNextMapEnumeratorPair`.

## See Also

### Related Documentation

- [`NSMapMember(_:_:_:_:)`](nsmapmember(________)~ae92f6.md) — Indicates whether a given table contains a given key.
- [`NSNextMapEnumeratorPair(_:_:_:)`](nsnextmapenumeratorpair(______)~c977ca.md) — Returns a Boolean value that indicates whether the next map-table pair in the enumeration are set.
- [`NSAllMapTableValues(_:)`](nsallmaptablevalues(__)~fc4ef8.md) — Returns all of the values in the specified table.
- [`NSMapGet(_:_:)`](nsmapget(____)~b0ffd4.md) — Returns a map table value for the specified key.
- [`NSAllMapTableKeys(_:)`](nsallmaptablekeys(__)~a5979f.md) — Returns all of the keys in the specified map table.

### Functions

- [`NSAllMapTableKeys(_:)`](nsallmaptablekeys(__)~a5979f.md) — Returns all of the keys in the specified map table.
- [`NSAllMapTableValues(_:)`](nsallmaptablevalues(__)~fc4ef8.md) — Returns all of the values in the specified table.
- [`NSCompareMapTables(_:_:)`](nscomparemaptables(____)~c0eac8.md) — Compares the elements of two map tables for equality.
- [`NSCopyMapTableWithZone(_:_:)`](nscopymaptablewithzone(____)~d64d4c.md) — Performs a shallow copy of the specified map table.
- [`NSCountMapTable(_:)`](nscountmaptable(__)~cc3586.md) — Returns the number of elements in a map table.
- [`NSCreateMapTable(_:_:_:)`](nscreatemaptable(______)~6f420a.md) — Creates a new map table in the default zone.
- [`NSCreateMapTableWithZone(_:_:_:_:)`](nscreatemaptablewithzone(________)~c19682.md) — Creates a new map table in the specified zone.
- [`NSEndMapTableEnumeration(_:)`](nsendmaptableenumeration(__)~7f6800.md) — Used when finished with an enumerator.
- [`NSFreeMapTable(_:)`](nsfreemaptable(__)~766f97.md) — Deletes the specified map table.
- [`NSMapGet(_:_:)`](nsmapget(____)~b0ffd4.md) — Returns a map table value for the specified key.
- [`NSMapInsert(_:_:_:)`](nsmapinsert(______)~040fac.md) — Inserts a key-value pair into the specified table.
- [`NSMapInsertIfAbsent(_:_:_:)`](nsmapinsertifabsent(______)~6a7150.md) — Inserts a key-value pair into the specified table.
- [`NSMapInsertKnownAbsent(_:_:_:)`](nsmapinsertknownabsent(______)~11ed57.md) — Inserts a key-value pair into the specified table if the pair had not been previously added.
- [`NSMapMember(_:_:_:_:)`](nsmapmember(________)~ae92f6.md) — Indicates whether a given table contains a given key.
- [`NSMapRemove(_:_:)`](nsmapremove(____)~be80e7.md) — Removes a key and corresponding value from the specified table.
