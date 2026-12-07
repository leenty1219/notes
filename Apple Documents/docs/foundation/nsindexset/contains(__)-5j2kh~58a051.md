---
title: "contains(_:)"
path: /documentation/foundation/nsindexset/contains(_:)-5j2kh
url: https://developer.apple.com/documentation/foundation/nsindexset/contains(_:)-5j2kh
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# contains(_:)

*Instance Method*

Indicates whether the receiving index set contains a superset of the indexes in another index set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func contains(_ indexSet: IndexSet) -> Bool
```

## Parameters

- `indexSet`: Index set being inquired about.

## Return Value

[`true`](../../swift/true.md) when the receiving index set contains a superset of the indexes in `indexSet`, [`false`](../../swift/false.md) otherwise.

## See Also

### Querying Index Sets

- [`contains(_:)`](contains(__)-bb19~e63906.md) — Indicates whether the index set contains a specific index.
- [`contains(in:)`](contains(in_)~c7ebe2.md) — Indicates whether the index set contains the indexes represented by an index range.
- [`intersects(in:)`](intersects(in_)~3f8570.md) — Indicates whether the index set contains any of the indexes in a range.
- [`count`](count.md) — The number of indexes in the index set.
- [`countOfIndexes(in:)`](countofindexes(in_)~dfac34.md) — Returns the number of indexes in the index set that are members of a given range.
- [`index(passingTest:)`](index(passingtest_)~9705a3.md) — Returns the index of the first object that passes the predicate Block test.
- [`indexes(passingTest:)`](indexes(passingtest_)~53911d.md) — Returns an `NSIndexSet` containing the receiving index set’s objects that pass the Block test.
- [`index(options:passingTest:)`](index(options_passingtest_)~d77332.md) — Returns the index of the first object that passes the predicate Block test using the specified enumeration options.
- [`indexes(options:passingTest:)`](indexes(options_passingtest_)~1ad5eb.md) — Returns an `NSIndexSet` containing the receiving index set’s objects that pass the Block test using the specified enumeration options.
- [`index(in:options:passingTest:)`](index(in_options_passingtest_)~c1a8f4.md) — Returns the index of the first object in the specified range that passes the predicate Block test.
- [`indexes(in:options:passingTest:)`](indexes(in_options_passingtest_)~0ec558.md) — Returns an `NSIndexSet` containing the receiving index set’s objects in the specified range that pass the Block test.
