---
title: "initWithMigrationStages:"
path: /documentation/coredata/nsstagedmigrationmanager/initwithmigrationstages:
url: https://developer.apple.com/documentation/coredata/nsstagedmigrationmanager/initwithmigrationstages:
kind: method
module: Core Data
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# initWithMigrationStages:

*Instance Method*

Creates a migration manager with the specified stages.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
- (instancetype) initWithMigrationStages:(NSArray<__kindof NSMigrationStage *> *) stages;
```

## Parameters

- `stages`: The array of migration stages to execute.

## Return Value

An initialized migration manager, or `nil` if Core Data can’t create one.

## Discussion

> **Important**
>
>  Core Data processes the migration stages in the order that you provide them.
