---
title: "registeredStoreTypes"
path: /documentation/coredata/nspersistentstorecoordinator/registeredstoretypes
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/registeredstoretypes
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# registeredStoreTypes

*Type Property*

The coordinator’s registered store types.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class var registeredStoreTypes: [String : NSValue] { get }
```

## Return Value

A dictionary of the registered store types—the keys are the store type strings, and the values are the [`NSPersistentStore`](../nspersistentstore.md) subclasses.

## See Also

### Registering store types

- [`registerStoreClass(_:type:)`](registerstoreclass(__type_)~b85b74.md) — Registers a persistent store subclass using the specified store type.
- [`registerStoreClass(_:forStoreType:)`](registerstoreclass(__forstoretype_)~3d05f4.md) — Registers a persistent store subclass using the specified store type identifier. *(deprecated)*
