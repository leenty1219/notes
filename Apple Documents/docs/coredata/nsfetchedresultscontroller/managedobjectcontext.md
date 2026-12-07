---
title: "managedObjectContext"
path: /documentation/coredata/nsfetchedresultscontroller/managedobjectcontext
url: https://developer.apple.com/documentation/coredata/nsfetchedresultscontroller/managedobjectcontext
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# managedObjectContext

*Instance Property*

The managed object context used to fetch objects.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var managedObjectContext: NSManagedObjectContext { get }
```

## Discussion

The controller registers to listen to change notifications on this context and properly update its result set and section information.

## See Also

### Getting Configuration Information

- [`fetchRequest`](fetchrequest.md) — The fetch request used to do the fetching.
- [`sectionNameKeyPath`](sectionnamekeypath.md) — The key path of the attribute that determines which section the fetched entity belongs to.
- [`cacheName`](cachename.md) — The name of the file used to cache section information.
- [`delegate`](delegate.md) — The object that is notified when the fetched results changed.
- [`deleteCache(withName:)`](deletecache(withname_)~f90ab1.md) — Deletes the cached section information with the given name.
