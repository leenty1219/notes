---
title: "NSStringFromHashTable(_:)"
path: /documentation/foundation/nsstringfromhashtable(_:)
url: https://developer.apple.com/documentation/foundation/nsstringfromhashtable(_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSStringFromHashTable(_:)

*Function*

Returns a string describing the hash table’s contents.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSStringFromHashTable(_ table: NSHashTable<AnyObject>) -> String
```

## Return Value

A string describing `table`’s contents.

## Discussion

The function iterates over the elements of `table`, and for each one appends the string returned by the `describe` callback function. If `NULL` was specified for the callback function, the hexadecimal value of each pointer is added to the string.

## See Also

### Functions

- [`NSAllHashTableObjects(_:)`](nsallhashtableobjects(__)~ba6825.md) — Returns all of the elements in the specified hash table.
- [`NSCompareHashTables(_:_:)`](nscomparehashtables(____)~75f30b.md) — Returns a Boolean value that indicates whether the elements of two hash tables are equal.
- [`NSCopyHashTableWithZone(_:_:)`](nscopyhashtablewithzone(____)~8e643c.md) — Performs a shallow copy of the specified hash table.
- [`NSCountHashTable(_:)`](nscounthashtable(__)~d2a819.md) — Returns the number of elements in a hash table.
- [`NSCreateHashTable(_:_:)`](nscreatehashtable(____)~65a203.md) — Creates and returns a new hash table.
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
