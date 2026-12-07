---
title: "fetch(_:)"
path: /documentation/coredata/nsmanagedobjectcontext/fetch(_:)-4xeoz
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/fetch(_:)-4xeoz
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 3.0+, macOS 10.4+, tvOS 3.0+, visionOS, watchOS 1.0+"
---

# fetch(_:)

*Instance Method*

Returns an array of items of the specified type that meet the fetch request’s critieria.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 3.0+, macOS 10.4+, tvOS 3.0+, visionOS, watchOS 1.0+

```swift
nonisolated func fetch<T>(_ request: NSFetchRequest<T>) throws -> [T] where T : NSFetchRequestResult
```

## Parameters

- `request`: The fetch request that specifies the search criteria.

## Mentioned in

- [Accessing data when the store changes](../accessing-data-when-the-store-changes.md)

## Discussion

This method fetches objects from the context and the persistent stores that you associate with the context’s persistent store coordinator. The method registers any objects it retrieves from a store with the context.

Consider the following when fetching:

- If the fetch request doesn’t have a predicate, it returns all instances of the specified entity.
- The fetch results include any object in the context that’s an instance of the request’s entity, and that meets the request’s criteria, even if the context has yet to save the object to a persistent store.
- The fetch request evalutes the in-memory state of each object. Therefore, the fetch results include any unsaved objects with changes that cause them to meet the request’s criteria, even if their counterparts in the persistent store don’t. Conversely, the results don’t include unsaved objects with in-memory changes that mean they no longer meet the criteria, even if their store versions do.
- The fetch results don’t include deleted objects, even if the context has yet to save the deletion to the persistent store.

A fetch never changes realized objects, or those with pending changes, without developer intervention. If you fetch objects, modify them, and then execute a new fetch that includes a superset of those objects, you don’t receive new instances of those objects. Instead, you receive the existing objects with their current in-memory state.

## See Also

### Registering and fetching objects

- [`fetch(_:)`](fetch(__)-38ys1~8337b7.md) — Returns an array of objects that meet the criteria of the specified fetch request.
- [`count(for:)`](count(for_)-93zbm~4d263a.md) — Returns the number of objects the specified request fetches when it executes.
- [`registeredObject(for:)`](registeredobject(for_)~c74c77.md) — Returns an object that exists in the context.
- [`object(with:)`](object(with_)~771f00.md) — Returns either an existing object from the context or a fault that represents that object.
- [`existingObject(with:)`](existingobject(with_)~2577e5.md) — Returns an existing object from either the context or the persistent store.
- [`registeredObjects`](registeredobjects.md) — The set of registered managed objects in the context.
- [`count(for:)`](count(for_)-3r91z~87afbe.md) — Returns a count of the objects the specified request fetches when it executes.
- [`execute(_:)`](execute(__)~155e94.md) — Passes a request to the persistent store without affecting the contents of the managed object context, and returns a persistent store result.
- [`refreshAllObjects()`](refreshallobjects().md) — Refreshes all of the registered managed objects in the context.
- [`retainsRegisteredObjects`](retainsregisteredobjects.md) — A Boolean value that indicates whether the context keeps strong references to all registered managed objects.
