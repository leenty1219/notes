---
title: "fetchRequest"
path: /documentation/coredata/nsfetchedresultscontroller/fetchrequest
url: https://developer.apple.com/documentation/coredata/nsfetchedresultscontroller/fetchrequest
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# fetchRequest

*Instance Property*

The fetch request used to do the fetching.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var fetchRequest: NSFetchRequest<ResultType> { get }
```

## Discussion

If you want to modify the fetch request, you must follow the steps described in [Modifying the fetch request](../nsfetchedresultscontroller.md#Modifying-the-fetch-request).

## See Also

### Related Documentation

- [`init(fetchRequest:managedObjectContext:sectionNameKeyPath:cacheName:)`](init(fetchrequest_managedobjectcontext_sectionnamekeypath_cachename_)~129548.md) — Returns a fetch request controller initialized using the given arguments.

### Getting Configuration Information

- [`managedObjectContext`](managedobjectcontext.md) — The managed object context used to fetch objects.
- [`sectionNameKeyPath`](sectionnamekeypath.md) — The key path of the attribute that determines which section the fetched entity belongs to.
- [`cacheName`](cachename.md) — The name of the file used to cache section information.
- [`delegate`](delegate.md) — The object that is notified when the fetched results changed.
- [`deleteCache(withName:)`](deletecache(withname_)~f90ab1.md) — Deletes the cached section information with the given name.
