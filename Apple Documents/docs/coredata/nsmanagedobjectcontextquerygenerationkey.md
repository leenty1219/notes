---
title: "NSManagedObjectContextQueryGenerationKey"
path: /documentation/coredata/nsmanagedobjectcontextquerygenerationkey
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontextquerygenerationkey
kind: var
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# NSManagedObjectContextQueryGenerationKey

*Global Variable*

Constant used to reference the query generation token.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
let NSManagedObjectContextQueryGenerationKey: String
```

## See Also

### Managing concurrency

- [`mergeChanges(fromRemoteContextSave:into:)`](nsmanagedobjectcontext/mergechanges(fromremotecontextsave_into_)~5be086.md) — Handles changes from other processes or from a serialized state.
- [`automaticallyMergesChangesFromParent`](nsmanagedobjectcontext/automaticallymergeschangesfromparent.md) — A Boolean value that indicates whether the context automatically merges changes saved to its persistent store coordinator or parent context.
- [`concurrencyType`](nsmanagedobjectcontext/concurrencytype-swift.property.md) — The concurrency type for the context.
- [`mergePolicy`](nsmanagedobjectcontext/mergepolicy.md) — The merge policy of the context.
- [`queryGenerationToken`](nsmanagedobjectcontext/querygenerationtoken.md) — Returns the token associated with the query generation currently in use by this context.
- [`transactionAuthor`](nsmanagedobjectcontext/transactionauthor.md) — The author for the context that is used as an identifier in persistent history transactions.
- [`mergeChanges(fromContextDidSave:)`](nsmanagedobjectcontext/mergechanges(fromcontextdidsave_)~322d00.md) — Merges the changes specified in a given notification.
- [`setQueryGenerationFrom(_:)`](nsmanagedobjectcontext/setquerygenerationfrom(__)~9a1065.md) — Sets the query generation this context should use.
