---
title: "configuration"
path: /documentation/coredata/nspersistentstoredescription/configuration
url: https://developer.apple.com/documentation/coredata/nspersistentstoredescription/configuration
kind: property
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# configuration

*Instance Property*

The name of the configuration used by this store.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var configuration: String? { get set }
```

## Discussion

This displays the name of a configuration in the receiver’s managed object model that will be used by the new store. The configuration can be `nil`, in which case no other configurations are allowed.

## See Also

### Configuring a Persistent Store Description

- [`url`](url.md) — The URL that the store will use for its location.
- [`timeout`](timeout.md) — The connection timeout for the associated store.
- [`type`](type.md) — The type of store this description represents.
- [`isReadOnly`](isreadonly.md) — A flag that indicates whether this store will be read-only.
- [`shouldAddStoreAsynchronously`](shouldaddstoreasynchronously.md) — A flag that determines whether the store is added asynchronously.
- [`shouldInferMappingModelAutomatically`](shouldinfermappingmodelautomatically.md) — A flag indicating whether a mapping model should be created automatically.
- [`shouldMigrateStoreAutomatically`](shouldmigratestoreautomatically.md) — A flag indicating whether the associated persistent store should be migrated automatically.
- [`setOption(_:forKey:)`](setoption(__forkey_)~241e27.md) — Sets an option on the store.
- [`setValue(_:forPragmaNamed:)`](setvalue(__forpragmanamed_)~3f2622.md) — Allows you to set pragmas for the SQLite store.
