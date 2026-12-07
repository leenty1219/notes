---
title: "registeredObject(for:)"
path: /documentation/coredata/nsmanagedobjectcontext/registeredobject(for:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/registeredobject(for:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# registeredObject(for:)

*Instance Method*

Returns an object that exists in the context.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func registeredObject(for objectID: NSManagedObjectID) -> NSManagedObject?
```

## Parameters

- `objectID`: The identifier of the object to retrieve. For more information, see [`NSManagedObjectID`](../nsmanagedobjectid.md).

## Return Value

The identified object, if it’s known to the context; otherwise, `nil`.

## Discussion

This method provides a convenient way to retrieve an object from the context’s [`registeredObjects`](registeredobjects.md) property. A `nil` return value means the context doesn’t recognize the specified object; the object might still exist in the persistent store. If you need to query both the context and the store, use [`existingObject(with:)`](existingobject(with_)~2577e5.md) instead.

## See Also

### Registering and fetching objects

- [`fetch(_:)`](fetch(__)-38ys1~8337b7.md) — Returns an array of objects that meet the criteria of the specified fetch request.
- [`fetch(_:)`](fetch(__)-4xeoz~e06852.md) — Returns an array of items of the specified type that meet the fetch request’s critieria.
- [`count(for:)`](count(for_)-93zbm~4d263a.md) — Returns the number of objects the specified request fetches when it executes.
- [`object(with:)`](object(with_)~771f00.md) — Returns either an existing object from the context or a fault that represents that object.
- [`existingObject(with:)`](existingobject(with_)~2577e5.md) — Returns an existing object from either the context or the persistent store.
- [`registeredObjects`](registeredobjects.md) — The set of registered managed objects in the context.
- [`count(for:)`](count(for_)-3r91z~87afbe.md) — Returns a count of the objects the specified request fetches when it executes.
- [`execute(_:)`](execute(__)~155e94.md) — Passes a request to the persistent store without affecting the contents of the managed object context, and returns a persistent store result.
- [`refreshAllObjects()`](refreshallobjects().md) — Refreshes all of the registered managed objects in the context.
- [`retainsRegisteredObjects`](retainsregisteredobjects.md) — A Boolean value that indicates whether the context keeps strong references to all registered managed objects.
