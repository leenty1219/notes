---
title: "init(_:)"
path: /documentation/coredata/nsstagedmigrationmanager/init(_:)
url: https://developer.apple.com/documentation/coredata/nsstagedmigrationmanager/init(_:)
kind: init
module: Core Data
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+, Swift 5.8+"
---

# init(_:)

*Initializer*

Creates a migration manager with the specified stages.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+, Swift 5.8+

```swift
convenience init(_ stages: [NSMigrationStage])
```

## Parameters

- `stages`: The array of migration stages to execute.

## Discussion

> **Important**
>
>  Core Data processes the migration stages in the order that you provide them.
