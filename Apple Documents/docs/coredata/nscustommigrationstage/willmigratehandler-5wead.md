---
title: "willMigrateHandler"
path: /documentation/coredata/nscustommigrationstage/willmigratehandler-5wead
url: https://developer.apple.com/documentation/coredata/nscustommigrationstage/willmigratehandler-5wead
kind: property
module: Core Data
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+, Swift 5.8+"
---

# willMigrateHandler

*Instance Property*

The handler to execute before the stage runs.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+, Swift 5.8+

```swift
var willMigrateHandler: ((NSStagedMigrationManager, NSCustomMigrationStage) throws -> Void)? { get set }
```

## Discussion

Use this handler to prepare the persistent store’s data for the pending migration. Access the store using the [`container`](../nsstagedmigrationmanager/container.md) property of the handler’s `migrationManager` parameter.

## See Also

### Assigning event handlers

- [`didMigrateHandler`](didmigratehandler-2zbss.md) — The handler to execute after the stage runs.
