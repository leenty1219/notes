---
title: "finishDeferredLightweightMigration()"
path: /documentation/coredata/nspersistentstorecoordinator/finishdeferredlightweightmigration()
url: https://developer.apple.com/documentation/coredata/nspersistentstorecoordinator/finishdeferredlightweightmigration()
kind: method
module: Core Data
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# finishDeferredLightweightMigration()

*Instance Method*

Executes all remaining tasks of a deferred lightweight migration.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
func finishDeferredLightweightMigration() throws
```

## Discussion

> **Note**
>
>  Enable deferred lightweight migrations before using this method. For more information, see [`NSPersistentStoreDeferredLightweightMigrationOptionKey`](../nspersistentstoredeferredlightweightmigrationoptionkey.md).

## See Also

### Deferring a store’s migrations

- [`NSPersistentStoreDeferredLightweightMigrationOptionKey`](../nspersistentstoredeferredlightweightmigrationoptionkey.md) — The key for enabling deferred lightweight migrations.
- [`finishDeferredLightweightMigrationTask()`](finishdeferredlightweightmigrationtask().md) — Executes a single pending task of a deferred lightweight migration.
