---
title: "init(managedObjectModel:)"
path: /documentation/coredata/nspersistentstorecoordinator/init(managedobjectmodel:)
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/init(managedobjectmodel:)
kind: init
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# init(managedObjectModel:)

*Initializer*

Creates a persistent store coordinator with the specified managed object model.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
init(managedObjectModel model: NSManagedObjectModel)
```

## Parameters

- `model`: A managed object model.

## Return Value

The receiver, initialized with `model`.

## See Also

### Creating a persistent store coordinator

- [Store options](../store-options.md) — The options keys that configure the behavior and characteristics of a persistent store.
- [Migration options](../migration-options.md) — The options keys that configure the migration behavior of a persistent store.
- [Store versions](../store-versions.md) — The metadata keys you use when comparing store versions.
