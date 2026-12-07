---
title: "init(objectID:)"
path: /documentation/coredata/nsatomicstorecachenode/init(objectid:)
url: https://developer.apple.com/documentation/coredata/nsatomicstorecachenode/init(objectid:)
kind: init
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(objectID:)

*Initializer*

Returns a cache node for the given managed object ID.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init(objectID moid: NSManagedObjectID)
```

## Parameters

- `moid`: A managed object ID.

## Return Value

A cache node for the given managed object ID, or `nil` if the node could not be initialized.

## See Also

### Related Documentation

- [Core Data Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreData/index.html#//apple_ref/doc/uid/TP40001075)
