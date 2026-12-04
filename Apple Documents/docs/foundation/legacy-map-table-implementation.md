---
title: "Legacy Map Table Implementation"
path: /documentation/foundation/legacy-map-table-implementation
url: https://developer.apple.com/documentation/foundation/legacy-map-table-implementation
kind: collectionGroup
module: Foundation
---

# Legacy Map Table Implementation

*API Collection*

## Topics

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
- [`NSMapInsert(_:_:_:)`](nsmapinsert(______)~040fac.md) — Inserts a key-value pair into the specified table.
- [`NSMapInsertIfAbsent(_:_:_:)`](nsmapinsertifabsent(______)~6a7150.md) — Inserts a key-value pair into the specified table.
- [`NSMapInsertKnownAbsent(_:_:_:)`](nsmapinsertknownabsent(______)~11ed57.md) — Inserts a key-value pair into the specified table if the pair had not been previously added.
- [`NSMapMember(_:_:_:_:)`](nsmapmember(________)~ae92f6.md) — Indicates whether a given table contains a given key.
- [`NSMapRemove(_:_:)`](nsmapremove(____)~be80e7.md) — Removes a key and corresponding value from the specified table.
- [`NSNextMapEnumeratorPair(_:_:_:)`](nsnextmapenumeratorpair(______)~c977ca.md) — Returns a Boolean value that indicates whether the next map-table pair in the enumeration are set.
- [`NSResetMapTable(_:)`](nsresetmaptable(__)~2734a4.md) — Deletes the elements of the specified map table.
- [`NSStringFromMapTable(_:)`](nsstringfrommaptable(__)~0402d9.md) — Returns a string describing the map table’s contents.

### Data Types

- [`NSMapEnumerator`](nsmapenumerator.md) — Allows successive elements of a map table to be returned each time this structure is passed to [`NSNextMapEnumeratorPair(_:_:_:)`](nsnextmapenumeratorpair(______)~c977ca.md).
- [NSMapTable](legacy-nsmaptable.md) — The opaque data type used by the functions described in Managing Map Tables.
- [`NSMapTableKeyCallBacks`](nsmaptablekeycallbacks.md) — The function pointers used to configure behavior of `NSMapTable` with respect to key elements within a map table.
- [`NSMapTableOptions`](nsmaptableoptions.md) — Constants used as components in a bitfield to specify the behavior of elements (keys and values) in an `NSMapTable` object.
- [`NSMapTableValueCallBacks`](nsmaptablevaluecallbacks.md) — The function pointers used to configure behavior of `NSMapTable` with respect to value elements within a map table.

### Constants

- [`NSIntegerMapKeyCallBacks`](nsintegermapkeycallbacks.md) — For keys that are pointer-sized quantities or smaller (for example, `int`, `long`, or `unichar`).
- [`NSIntMapKeyCallBacks`](nsintmapkeycallbacks.md) — For keys that are pointer-sized quantities or smaller (for example, `int`, `long`, or `unichar`). *(deprecated)*
- [`NSNonOwnedPointerMapKeyCallBacks`](nsnonownedpointermapkeycallbacks.md) — For keys that are pointers not freed.
- [`NSNonOwnedPointerOrNullMapKeyCallBacks`](nsnonownedpointerornullmapkeycallbacks.md) — For keys that are pointers not freed, or `NULL`.
- [`NSNonRetainedObjectMapKeyCallBacks`](nsnonretainedobjectmapkeycallbacks.md) — For sets of objects, but without retaining/releasing.
- [`NSObjectMapKeyCallBacks`](nsobjectmapkeycallbacks.md) — For keys that are objects.
- [`NSOwnedPointerMapKeyCallBacks`](nsownedpointermapkeycallbacks.md) — For keys that are pointers, with transfer of ownership upon insertion.

### Constants

- [`NSIntegerMapValueCallBacks`](nsintegermapvaluecallbacks.md) — For values that are pointer-sized quantities, (for example, `int`, `long`, or `unichar`).
- [`NSIntMapValueCallBacks`](nsintmapvaluecallbacks.md) — For values that are pointer-sized quantities, (for example, `int`, `long`, or `unichar`). *(deprecated)*
- [`NSNonOwnedPointerMapValueCallBacks`](nsnonownedpointermapvaluecallbacks.md) — For values that are not owned pointers.
- [`NSOwnedPointerMapValueCallBacks`](nsownedpointermapvaluecallbacks.md) — For values that are owned pointers.
- [`NSNonRetainedObjectMapValueCallBacks`](nsnonretainedobjectmapvaluecallbacks.md) — For sets of objects, but without retaining/releasing.
- [`NSObjectMapValueCallBacks`](nsobjectmapvaluecallbacks.md) — For values that are objects.

## See Also

### Deprecated


