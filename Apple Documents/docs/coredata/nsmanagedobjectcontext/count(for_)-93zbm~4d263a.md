---
title: "count(for:)"
path: /documentation/coredata/nsmanagedobjectcontext/count(for:)-93zbm
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/count(for:)-93zbm
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# count(for:)

*Instance Method*

Returns the number of objects the specified request fetches when it executes.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func count(for request: NSFetchRequest<any NSFetchRequestResult>) throws -> Int
```

## Parameters

- `request`: A fetch request that specifies the search criteria for the fetch.

## Return Value

The number of objects a given fetch request would have returned if it had been passed to [`fetch(_:)`](fetch(__)-38ys1~8337b7.md), or `NSNotFound` if an error occurs.

## See Also

### Registering and fetching objects

- [`fetch(_:)`](fetch(__)-38ys1~8337b7.md) — Returns an array of objects that meet the criteria of the specified fetch request.
- [`fetch(_:)`](fetch(__)-4xeoz~e06852.md) — Returns an array of items of the specified type that meet the fetch request’s critieria.
- [`registeredObject(for:)`](registeredobject(for_)~c74c77.md) — Returns an object that exists in the context.
- [`object(with:)`](object(with_)~771f00.md) — Returns either an existing object from the context or a fault that represents that object.
- [`existingObject(with:)`](existingobject(with_)~2577e5.md) — Returns an existing object from either the context or the persistent store.
- [`registeredObjects`](registeredobjects.md) — The set of registered managed objects in the context.
- [`count(for:)`](count(for_)-3r91z~87afbe.md) — Returns a count of the objects the specified request fetches when it executes.
- [`execute(_:)`](execute(__)~155e94.md) — Passes a request to the persistent store without affecting the contents of the managed object context, and returns a persistent store result.
- [`refreshAllObjects()`](refreshallobjects().md) — Refreshes all of the registered managed objects in the context.
- [`retainsRegisteredObjects`](retainsregisteredobjects.md) — A Boolean value that indicates whether the context keeps strong references to all registered managed objects.
