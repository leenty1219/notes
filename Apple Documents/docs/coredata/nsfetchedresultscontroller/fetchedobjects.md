---
title: "fetchedObjects"
path: /documentation/coredata/nsfetchedresultscontroller/fetchedobjects
url: https://developer.apple.com/documentation/coredata/nsfetchedresultscontroller/fetchedobjects
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# fetchedObjects

*Instance Property*

The results of the fetch.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var fetchedObjects: [ResultType]? { get }
```

## Discussion

The value of the property is `nil` if [`performFetch()`](performfetch().md) hasn’t been called.

The results array only includes instances of the entity specified by the fetch request ([`fetchRequest`](fetchrequest.md)) and that match its predicate. (If the fetch request has no predicate, then the results array includes all instances of the entity specified by the fetch request.)

The results array reflects the in-memory state of managed objects in the controller’s managed object context, not their state in the persistent store. The returned array does not, however, update as managed objects are inserted, modified, or deleted.

## See Also

### Related Documentation

- [`fetch(_:)`](../nsmanagedobjectcontext/fetch(__)-38ys1~8337b7.md) — Returns an array of objects that meet the criteria of the specified fetch request.

### Accessing Results

- [`object(at:)`](object(at_)~332492.md) — Returns the object at the given index path in the fetch results.
- [`indexPath(forObject:)`](indexpath(forobject_)~7dac26.md) — Returns the index path of a given object.
