---
title: "init(source:newVersion:oldVersion:cachedSnapshot:persistedSnapshot:)"
path: /documentation/coredata/nsmergeconflict/init(source:newversion:oldversion:cachedsnapshot:persistedsnapshot:)
url: https://developer.apple.com/documentation/coredata/nsmergeconflict/init(source:newversion:oldversion:cachedsnapshot:persistedsnapshot:)
kind: init
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(source:newVersion:oldVersion:cachedSnapshot:persistedSnapshot:)

*Initializer*

Initializes a merge conflict.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init(source srcObject: NSManagedObject, newVersion newvers: Int, oldVersion oldvers: Int, cachedSnapshot cachesnap: [String : Any]?, persistedSnapshot persnap: [String : Any]?)
```

## Parameters

- `srcObject`: The source object for the conflict.
- `newvers`: The new version number for the change.

  A value of 0 means the object was deleted and the corresponding snapshot is `nil`.
- `oldvers`: The old version number for the change.
- `cachesnap`: A dictionary containing the values of `srcObject` held in the persistent store coordinator layer.
- `persnap`: A dictionary containing the values of `srcObject` held in the persistent store.

## Return Value

A merge conflict object initialized with the given parameters.

## See Also

### Related Documentation

- [Core Data Model Versioning and Data Migration Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreDataVersioning/Articles/Introduction.html#//apple_ref/doc/uid/TP40004399)
