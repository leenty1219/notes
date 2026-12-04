---
title: "deleteCache(withName:)"
path: /documentation/coredata/nsfetchedresultscontroller/deletecache(withname:)
url: https://developer.apple.com/documentation/coredata/nsfetchedresultscontroller/deletecache(withname:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# deleteCache(withName:)

*Type Method*

Deletes the cached section information with the given name.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class func deleteCache(withName name: String?)
```

## Parameters

- `name`: The name of the cache file to delete.

  If `name` is `nil`, deletes all cache files.

## See Also

### Getting Configuration Information

- [`fetchRequest`](fetchrequest.md) — The fetch request used to do the fetching.
- [`managedObjectContext`](managedobjectcontext.md) — The managed object context used to fetch objects.
- [`sectionNameKeyPath`](sectionnamekeypath.md) — The key path of the attribute that determines which section the fetched entity belongs to.
- [`cacheName`](cachename.md) — The name of the file used to cache section information.
- [`delegate`](delegate.md) — The object that is notified when the fetched results changed.
