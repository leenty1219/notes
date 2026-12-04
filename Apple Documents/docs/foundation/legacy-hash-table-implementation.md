---
title: "Legacy Hash Table Implementation"
path: /documentation/foundation/legacy-hash-table-implementation
url: https://developer.apple.com/documentation/foundation/legacy-hash-table-implementation
kind: collectionGroup
module: Foundation
---

# Legacy Hash Table Implementation

*API Collection*

## Topics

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
- [`NSResetHashTable(_:)`](nsresethashtable(__)~6bf75f.md) — Deletes the elements of the specified hash table.
- [`NSStringFromHashTable(_:)`](nsstringfromhashtable(__)~ed1939.md) — Returns a string describing the hash table’s contents.

### Data Types

- [`NSHashEnumerator`](nshashenumerator.md) — Allows successive elements of a hash table to be returned each time this structure is passed to [`NSNextHashEnumeratorItem(_:)`](nsnexthashenumeratoritem(__)~ab9329.md).
- [`NSHashTableCallBacks`](nshashtablecallbacks.md) — Defines a structure that contains the function pointers used to configure behavior of `NSHashTable` with respect to elements within a hash table.
- [`NSHashTableOptions`](nshashtableoptions.md) — Components in a bit-field to specify the behavior of elements in an [`NSHashTable`](nshashtable.md) object.

### Constants

- [`NSIntegerHashCallBacks`](nsintegerhashcallbacks.md) — For sets of `NSInteger`-sized quantities or smaller (for example, `int`, `long`, or `unichar`).
- [`NSNonOwnedPointerHashCallBacks`](nsnonownedpointerhashcallbacks.md) — For sets of pointers, hashed by address.
- [`NSNonRetainedObjectHashCallBacks`](nsnonretainedobjecthashcallbacks.md) — For sets of objects, but without retaining/releasing.
- [`NSObjectHashCallBacks`](nsobjecthashcallbacks.md) — For sets of objects (similar to `NSSet`).
- [`NSOwnedObjectIdentityHashCallBacks`](nsownedobjectidentityhashcallbacks.md) — For sets of objects, with transfer of ownership upon insertion, using pointer equality.
- [`NSOwnedPointerHashCallBacks`](nsownedpointerhashcallbacks.md) — For sets of pointers, with transfer of ownership upon insertion.
- [`NSPointerToStructHashCallBacks`](nspointertostructhashcallbacks.md) — For sets of pointers to structs, when the first field of the struct is `int`-sized.

## See Also

### Deprecated


