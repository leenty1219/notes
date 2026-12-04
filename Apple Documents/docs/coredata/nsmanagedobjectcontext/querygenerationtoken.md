---
title: "queryGenerationToken"
path: /documentation/coredata/nsmanagedobjectcontext/querygenerationtoken
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/querygenerationtoken
kind: property
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# queryGenerationToken

*Instance Property*

Returns the token associated with the query generation currently in use by this context.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var queryGenerationToken: NSQueryGenerationToken? { get }
```

## Mentioned in

- [Accessing data when the store changes](../accessing-data-when-the-store-changes.md)

## See Also

### Managing concurrency

- [`NSManagedObjectContextQueryGenerationKey`](../nsmanagedobjectcontextquerygenerationkey.md) — Constant used to reference the query generation token.
- [`mergeChanges(fromRemoteContextSave:into:)`](mergechanges(fromremotecontextsave_into_)~5be086.md) — Handles changes from other processes or from a serialized state.
- [`automaticallyMergesChangesFromParent`](automaticallymergeschangesfromparent.md) — A Boolean value that indicates whether the context automatically merges changes saved to its persistent store coordinator or parent context.
- [`concurrencyType`](concurrencytype-swift.property.md) — The concurrency type for the context.
- [`mergePolicy`](mergepolicy.md) — The merge policy of the context.
- [`transactionAuthor`](transactionauthor.md) — The author for the context that is used as an identifier in persistent history transactions.
- [`mergeChanges(fromContextDidSave:)`](mergechanges(fromcontextdidsave_)~322d00.md) — Merges the changes specified in a given notification.
- [`setQueryGenerationFrom(_:)`](setquerygenerationfrom(__)~9a1065.md) — Sets the query generation this context should use.
