---
title: "sectionNameKeyPath"
path: /documentation/coredata/nsfetchedresultscontroller/sectionnamekeypath
url: https://developer.apple.com/documentation/coredata/nsfetchedresultscontroller/sectionnamekeypath
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# sectionNameKeyPath

*Instance Property*

The key path of the attribute that determines which section the fetched entity belongs to.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var sectionNameKeyPath: String? { get }
```

## Discussion

This property returns the value you specify for the `sectionNameKeyPath` parameter when you initialize the fetched results controller.

If the controller generates sections, typically this property’s value matches the specified key path of the first sort descriptor in the controller’s fetch request. If the two key paths don’t match, then they must generate the same relative ordering. For example, the fetch request’s first sort descriptor might specify the key path of a persistent attribute, but [`sectionNameKeyPath`](sectionnamekeypath.md) might specify the key path of a transient attribute that derives its value from the persistent one.

## See Also

### Getting Configuration Information

- [`fetchRequest`](fetchrequest.md) — The fetch request used to do the fetching.
- [`managedObjectContext`](managedobjectcontext.md) — The managed object context used to fetch objects.
- [`cacheName`](cachename.md) — The name of the file used to cache section information.
- [`delegate`](delegate.md) — The object that is notified when the fetched results changed.
- [`deleteCache(withName:)`](deletecache(withname_)~f90ab1.md) — Deletes the cached section information with the given name.
