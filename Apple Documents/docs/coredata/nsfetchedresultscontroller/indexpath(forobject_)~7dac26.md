---
title: "indexPath(forObject:)"
path: /documentation/coredata/nsfetchedresultscontroller/indexpath(forobject:)
url: https://developer.apple.com/documentation/coredata/nsfetchedresultscontroller/indexpath(forobject:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# indexPath(forObject:)

*Instance Method*

Returns the index path of a given object.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func indexPath(forObject object: ResultType) -> IndexPath?
```

## Parameters

- `object`: An object in the receiver’s fetch results.

## Return Value

The index path of `object` in the receiver’s fetch results, or `nil` if `object` could not be found.

## Discussion

In versions of iOS before 3.2, this method raises an exception if `object` is not contained in the receiver’s fetch results.

## See Also

### Accessing Results

- [`fetchedObjects`](fetchedobjects.md) — The results of the fetch.
- [`object(at:)`](object(at_)~332492.md) — Returns the object at the given index path in the fetch results.
