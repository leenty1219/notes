---
title: "indexes(options:passingTest:)"
path: /documentation/foundation/nsindexset/indexes(options:passingtest:)
url: https://developer.apple.com/documentation/foundation/nsindexset/indexes(options:passingtest:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# indexes(options:passingTest:)

*Instance Method*

Returns an `NSIndexSet` containing the receiving index set’s objects that pass the Block test using the specified enumeration options.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func indexes(options opts: NSEnumerationOptions = [], passingTest predicate: (Int, UnsafeMutablePointer<ObjCBool>) -> Bool) -> IndexSet
```

## Parameters

- `opts`: A bitmask that specifies the options for the enumeration (whether it should be performed concurrently and whether it should be performed in reverse order). See [`NSEnumerationOptions`](../nsenumerationoptions.md) for the supported values.
- `predicate`: The Block to apply to elements in the set.

  The Block takes two arguments:

  - **idx**: The index of the object.
- **stop**: A reference to a Boolean value. The block can set the value to [`true`](../../swift/true.md) to stop further processing of the set. The `stop` argument is an out-only argument. You should only ever set this Boolean to YES within the Block.

  The Block returns a Boolean value that indicates whether `obj` passed the test.

## Return Value

An `NSIndexSet` containing the indexes of the receiving index set that passed the predicate Block test.

## See Also

### Querying Index Sets

- [`contains(_:)`](contains(__)-bb19~e63906.md) — Indicates whether the index set contains a specific index.
- [`contains(_:)`](contains(__)-5j2kh~58a051.md) — Indicates whether the receiving index set contains a superset of the indexes in another index set.
- [`contains(in:)`](contains(in_)~c7ebe2.md) — Indicates whether the index set contains the indexes represented by an index range.
- [`intersects(in:)`](intersects(in_)~3f8570.md) — Indicates whether the index set contains any of the indexes in a range.
- [`count`](count.md) — The number of indexes in the index set.
- [`countOfIndexes(in:)`](countofindexes(in_)~dfac34.md) — Returns the number of indexes in the index set that are members of a given range.
- [`index(passingTest:)`](index(passingtest_)~9705a3.md) — Returns the index of the first object that passes the predicate Block test.
- [`indexes(passingTest:)`](indexes(passingtest_)~53911d.md) — Returns an `NSIndexSet` containing the receiving index set’s objects that pass the Block test.
- [`index(options:passingTest:)`](index(options_passingtest_)~d77332.md) — Returns the index of the first object that passes the predicate Block test using the specified enumeration options.
- [`index(in:options:passingTest:)`](index(in_options_passingtest_)~c1a8f4.md) — Returns the index of the first object in the specified range that passes the predicate Block test.
- [`indexes(in:options:passingTest:)`](indexes(in_options_passingtest_)~0ec558.md) — Returns an `NSIndexSet` containing the receiving index set’s objects in the specified range that pass the Block test.
