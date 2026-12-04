---
title: "cacheName"
path: /documentation/coredata/nsfetchedresultscontroller/cachename
url: https://developer.apple.com/documentation/coredata/nsfetchedresultscontroller/cachename
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# cacheName

*Instance Property*

The name of the file used to cache section information.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var cacheName: String? { get }
```

## Discussion

The file itself is stored in a private directory; you can only access it by name using [`deleteCache(withName:)`](deletecache(withname_)~f90ab1.md)

## See Also

### Related Documentation

- [`init(fetchRequest:managedObjectContext:sectionNameKeyPath:cacheName:)`](init(fetchrequest_managedobjectcontext_sectionnamekeypath_cachename_)~129548.md) — Returns a fetch request controller initialized using the given arguments.

### Getting Configuration Information

- [`fetchRequest`](fetchrequest.md) — The fetch request used to do the fetching.
- [`managedObjectContext`](managedobjectcontext.md) — The managed object context used to fetch objects.
- [`sectionNameKeyPath`](sectionnamekeypath.md) — The key path of the attribute that determines which section the fetched entity belongs to.
- [`delegate`](delegate.md) — The object that is notified when the fetched results changed.
- [`deleteCache(withName:)`](deletecache(withname_)~f90ab1.md) — Deletes the cached section information with the given name.
