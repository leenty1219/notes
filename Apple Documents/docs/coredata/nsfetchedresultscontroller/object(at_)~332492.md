---
title: "object(at:)"
path: /documentation/coredata/nsfetchedresultscontroller/object(at:)
url: https://developer.apple.com/documentation/coredata/nsfetchedresultscontroller/object(at:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# object(at:)

*Instance Method*

Returns the object at the given index path in the fetch results.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func object(at indexPath: IndexPath) -> ResultType
```

## Parameters

- `indexPath`: An index path in the fetch results.

  If `indexPath` does not describe a valid index path in the fetch results, an exception is raised.

## Return Value

The object at a given index path in the fetch results.

## See Also

### Accessing Results

- [`fetchedObjects`](fetchedobjects.md) — The results of the fetch.
- [`indexPath(forObject:)`](indexpath(forobject_)~7dac26.md) — Returns the index path of a given object.
