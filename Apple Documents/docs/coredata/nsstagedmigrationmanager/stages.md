---
title: "stages"
path: /documentation/coredata/nsstagedmigrationmanager/stages
url: https://developer.apple.com/documentation/coredata/nsstagedmigrationmanager/stages
kind: property
module: Core Data
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# stages

*Instance Property*

The migration stages.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
var stages: [NSMigrationStage] { get }
```

## Discussion

Core Data sets this property to the `stages` parameter you specify when creating the migration manager.
