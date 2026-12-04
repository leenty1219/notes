---
title: "execute(_:with:)"
path: /documentation/coredata/nspersistentstorecoordinator/execute(_:with:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/execute(_:with:)
kind: method
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# execute(_:with:)

*Instance Method*

Executes the specified request on each of the coordinator’s persistent stores.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func execute(_ request: NSPersistentStoreRequest, with context: NSManagedObjectContext) throws -> Any
```

## Parameters

- `request`: A fetch or save request.
- `context`: The context against which `request` should be executed.

## Return Value

An array containing managed objects, managed object IDs, or dictionaries as appropriate for a fetch request; an empty array if `request` is a save request, or `nil` if an error occurred.

## Discussion

User defined requests return arrays of arrays, where a nested array is the result returned from a single store.

## See Also

### Performing tasks

- [`perform(_:)`](perform(__)-74udx~689410.md) — Executes the provided closure asynchronously on the coordinator’s queue and awaits the result.
- [`performAndWait(_:)`](performandwait(__)-15ude~c0f27a.md) — Executes the provided closure on the coordinator’s queue and waits for it to finish.
- [`perform(_:)`](perform(__)-7jqb~c8b83b.md) — Executes the provided closure asynchronously on the coordinator’s queue. *(deprecated)*
- [`performAndWait(_:)`](performandwait(__)-d3kq~608edf.md) — Executes the provided closure on the coordinator’s queue and waits for it to finish. *(deprecated)*
