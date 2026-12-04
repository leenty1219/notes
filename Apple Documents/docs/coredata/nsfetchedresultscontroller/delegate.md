---
title: "delegate"
path: /documentation/coredata/nsfetchedresultscontroller/delegate
url: https://developer.apple.com/documentation/coredata/nsfetchedresultscontroller/delegate
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# delegate

*Instance Property*

The object that is notified when the fetched results changed.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
unowned(unsafe) var delegate: (any NSFetchedResultsControllerDelegate)? { get set }
```

## Discussion

If you do not specify a delegate, the controller does not track changes to managed objects associated with its managed object context.

## See Also

### Getting Configuration Information

- [`fetchRequest`](fetchrequest.md) — The fetch request used to do the fetching.
- [`managedObjectContext`](managedobjectcontext.md) — The managed object context used to fetch objects.
- [`sectionNameKeyPath`](sectionnamekeypath.md) — The key path of the attribute that determines which section the fetched entity belongs to.
- [`cacheName`](cachename.md) — The name of the file used to cache section information.
- [`deleteCache(withName:)`](deletecache(withname_)~f90ab1.md) — Deletes the cached section information with the given name.
