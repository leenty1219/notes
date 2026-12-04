---
title: "shouldInferMappingModelAutomatically"
path: /documentation/coredata/nspersistentstoredescription/shouldinfermappingmodelautomatically
url: https://developer.apple.com/documentation/coredata/nspersistentstoredescription/shouldinfermappingmodelautomatically
kind: property
module: Core Data
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# shouldInferMappingModelAutomatically

*Instance Property*

A flag indicating whether a mapping model should be created automatically.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var shouldInferMappingModelAutomatically: Bool { get set }
```

## Discussion

If this flag is set to [`true`](../../swift/true.md) and the value of the [`shouldMigrateStoreAutomatically`](shouldmigratestoreautomatically.md) is [`true`](../../swift/true.md), the coordinator attempts to infer a mapping model if none can be found. The default for this flag is [`true`](../../swift/true.md).

## See Also

### Configuring a Persistent Store Description

- [`url`](url.md) — The URL that the store will use for its location.
- [`configuration`](configuration.md) — The name of the configuration used by this store.
- [`timeout`](timeout.md) — The connection timeout for the associated store.
- [`type`](type.md) — The type of store this description represents.
- [`isReadOnly`](isreadonly.md) — A flag that indicates whether this store will be read-only.
- [`shouldAddStoreAsynchronously`](shouldaddstoreasynchronously.md) — A flag that determines whether the store is added asynchronously.
- [`shouldMigrateStoreAutomatically`](shouldmigratestoreautomatically.md) — A flag indicating whether the associated persistent store should be migrated automatically.
- [`setOption(_:forKey:)`](setoption(__forkey_)~241e27.md) — Sets an option on the store.
- [`setValue(_:forPragmaNamed:)`](setvalue(__forpragmanamed_)~3f2622.md) — Allows you to set pragmas for the SQLite store.
