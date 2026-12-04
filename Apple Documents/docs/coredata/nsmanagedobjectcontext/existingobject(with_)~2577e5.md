---
title: "existingObject(with:)"
path: /documentation/coredata/nsmanagedobjectcontext/existingobject(with:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/existingobject(with:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# existingObject(with:)

*Instance Method*

Returns an existing object from either the context or the persistent store.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func existingObject(with objectID: NSManagedObjectID) throws -> NSManagedObject
```

## Parameters

- `objectID`: The identifier of the object to retrieve. For more information, see [`NSManagedObjectID`](../nsmanagedobjectid.md).

## Return Value

The identified object from either the context or the persistent store.

## Discussion

If the context recognizes the specified object, the method returns that object. Otherwise, the context fetches and returns a fully realized object from the persistent store; unlike [`object(with:)`](object(with_)~771f00.md), this method never returns a fault. If the object doesn’t exist in both the context and the persistent store, the method throws an error.

## See Also

### Registering and fetching objects

- [`fetch(_:)`](fetch(__)-38ys1~8337b7.md) — Returns an array of objects that meet the criteria of the specified fetch request.
- [`fetch(_:)`](fetch(__)-4xeoz~e06852.md) — Returns an array of items of the specified type that meet the fetch request’s critieria.
- [`count(for:)`](count(for_)-93zbm~4d263a.md) — Returns the number of objects the specified request fetches when it executes.
- [`registeredObject(for:)`](registeredobject(for_)~c74c77.md) — Returns an object that exists in the context.
- [`object(with:)`](object(with_)~771f00.md) — Returns either an existing object from the context or a fault that represents that object.
- [`registeredObjects`](registeredobjects.md) — The set of registered managed objects in the context.
- [`count(for:)`](count(for_)-3r91z~87afbe.md) — Returns a count of the objects the specified request fetches when it executes.
- [`execute(_:)`](execute(__)~155e94.md) — Passes a request to the persistent store without affecting the contents of the managed object context, and returns a persistent store result.
- [`refreshAllObjects()`](refreshallobjects().md) — Refreshes all of the registered managed objects in the context.
- [`retainsRegisteredObjects`](retainsregisteredobjects.md) — A Boolean value that indicates whether the context keeps strong references to all registered managed objects.
