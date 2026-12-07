---
title: "timeout"
path: /documentation/coredata/nspersistentstoredescription/timeout
url: https://developer.apple.com/documentation/coredata/nspersistentstoredescription/timeout
kind: property
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# timeout

*Instance Property*

The connection timeout for the associated store.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var timeout: TimeInterval { get set }
```

## Discussion

This is a convenience method for setting the [`NSPersistentStoreTimeoutOption`](../nspersistentstoretimeoutoption.md) on the associated store.

## See Also

### Configuring a Persistent Store Description

- [`url`](url.md) — The URL that the store will use for its location.
- [`configuration`](configuration.md) — The name of the configuration used by this store.
- [`type`](type.md) — The type of store this description represents.
- [`isReadOnly`](isreadonly.md) — A flag that indicates whether this store will be read-only.
- [`shouldAddStoreAsynchronously`](shouldaddstoreasynchronously.md) — A flag that determines whether the store is added asynchronously.
- [`shouldInferMappingModelAutomatically`](shouldinfermappingmodelautomatically.md) — A flag indicating whether a mapping model should be created automatically.
- [`shouldMigrateStoreAutomatically`](shouldmigratestoreautomatically.md) — A flag indicating whether the associated persistent store should be migrated automatically.
- [`setOption(_:forKey:)`](setoption(__forkey_)~241e27.md) — Sets an option on the store.
- [`setValue(_:forPragmaNamed:)`](setvalue(__forpragmanamed_)~3f2622.md) — Allows you to set pragmas for the SQLite store.
