---
title: "transactionAuthor"
path: /documentation/coredata/nsmanagedobjectcontext/transactionauthor
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/transactionauthor
kind: property
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# transactionAuthor

*Instance Property*

The author for the context that is used as an identifier in persistent history transactions.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var transactionAuthor: String? { get set }
```

## Mentioned in

- [Consuming relevant store changes](../consuming-relevant-store-changes.md)

## Discussion

Set a managed object context’s [`transactionAuthor`](transactionauthor.md) before saving it to differentiate among multiple call sites that modify the same context. Doing this records an [`author`](../nspersistenthistorytransaction/author.md) in subsequent transactions.

```swift
func addColor(_ name: String, in context: NSManagedObjectContext) {
    let color = Color(context: context)
    color.name = name
    color.creationDate = Date()

    // set the transaction author
    context.transactionAuthor = "addColor"
    persistentContainer.saveContext(context)
    context.transactionAuthor = nil
}
```

Reset the context’s [`transactionAuthor`](transactionauthor.md) to nil after the save to prevent misattribution of future transactions.

## See Also

### Managing concurrency

- [`NSManagedObjectContextQueryGenerationKey`](../nsmanagedobjectcontextquerygenerationkey.md) — Constant used to reference the query generation token.
- [`mergeChanges(fromRemoteContextSave:into:)`](mergechanges(fromremotecontextsave_into_)~5be086.md) — Handles changes from other processes or from a serialized state.
- [`automaticallyMergesChangesFromParent`](automaticallymergeschangesfromparent.md) — A Boolean value that indicates whether the context automatically merges changes saved to its persistent store coordinator or parent context.
- [`concurrencyType`](concurrencytype-swift.property.md) — The concurrency type for the context.
- [`mergePolicy`](mergepolicy.md) — The merge policy of the context.
- [`queryGenerationToken`](querygenerationtoken.md) — Returns the token associated with the query generation currently in use by this context.
- [`mergeChanges(fromContextDidSave:)`](mergechanges(fromcontextdidsave_)~322d00.md) — Merges the changes specified in a given notification.
- [`setQueryGenerationFrom(_:)`](setquerygenerationfrom(__)~9a1065.md) — Sets the query generation this context should use.
