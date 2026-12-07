---
title: "NSCreateHashTable(_:_:)"
path: /documentation/foundation/nscreatehashtable(_:_:)
url: https://developer.apple.com/documentation/foundation/nscreatehashtable(_:_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSCreateHashTable(_:_:)

*Function*

Creates and returns a new hash table.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSCreateHashTable(_ callBacks: NSHashTableCallBacks, _ capacity: Int) -> NSHashTable<AnyObject>
```

## Return Value

A pointer to an NSHashTable created in the default zone.

## Discussion

The table’s size is dependent on (but generally not equal to) `capacity`. If `capacity` is 0, a small hash table is created. The [`NSHashTableCallBacks`](nshashtablecallbacks.md) structure `callBacks` has five pointers to functions, with the following defaults: pointer hashing, if `hash` is `NULL`; pointer equality, if `isEqual` is `NULL`; no callback upon adding an element, if `retain` is `NULL`; no callback upon removing an element, if `release` is `NULL`; and a function returning a pointer’s hexadecimal value as a string, if `describe` is `NULL`. The hashing function must be defined such that if two data elements are equal, as defined by the comparison function, the values produced by hashing on these elements must also be equal. Also, data elements must remain invariant if the value of the hashing function depends on them; for example, if the hashing function operates directly on the characters of a string, that string can’t change.

## See Also

### Related Documentation

- [`NSCreateHashTableWithZone(_:_:_:)`](nscreatehashtablewithzone(______)~530e33.md) — Creates a new hash table in a given zone.
- [`NSCopyHashTableWithZone(_:_:)`](nscopyhashtablewithzone(____)~8e643c.md) — Performs a shallow copy of the specified hash table.

### Functions

- [`NSAllHashTableObjects(_:)`](nsallhashtableobjects(__)~ba6825.md) — Returns all of the elements in the specified hash table.
- [`NSCompareHashTables(_:_:)`](nscomparehashtables(____)~75f30b.md) — Returns a Boolean value that indicates whether the elements of two hash tables are equal.
- [`NSCopyHashTableWithZone(_:_:)`](nscopyhashtablewithzone(____)~8e643c.md) — Performs a shallow copy of the specified hash table.
- [`NSCountHashTable(_:)`](nscounthashtable(__)~d2a819.md) — Returns the number of elements in a hash table.
- [`NSCreateHashTableWithZone(_:_:_:)`](nscreatehashtablewithzone(______)~530e33.md) — Creates a new hash table in a given zone.
- [`NSEndHashTableEnumeration(_:)`](nsendhashtableenumeration(__)~1ea13e.md) — Used when finished with an enumerator.
- [`NSEnumerateHashTable(_:)`](nsenumeratehashtable(__)~685049.md) — Creates an enumerator for the specified hash table.
- [`NSFreeHashTable(_:)`](nsfreehashtable(__)~982bbc.md) — Deletes the specified hash table.
- [`NSHashGet(_:_:)`](nshashget(____)~8228c1.md) — Returns an element of the hash table.
- [`NSHashInsert(_:_:)`](nshashinsert(____)~018ece.md) — Adds an element to the specified hash table.
- [`NSHashInsertIfAbsent(_:_:)`](nshashinsertifabsent(____)~8c556a.md) — Adds an element to the specified hash table only if the table does not already contain the element.
- [`NSHashInsertKnownAbsent(_:_:)`](nshashinsertknownabsent(____)~16add3.md) — Adds an element to the specified hash table.
- [`NSHashRemove(_:_:)`](nshashremove(____)~75f51b.md) — Removes an element from the specified hash table.
- [`NSNextHashEnumeratorItem(_:)`](nsnexthashenumeratoritem(__)~ab9329.md) — Returns the next hash-table element in the enumeration.
- [`NSResetHashTable(_:)`](nsresethashtable(__)~6bf75f.md) — Deletes the elements of the specified hash table.
