---
title: "migrationProgress"
path: /documentation/coredata/nsmigrationmanager/migrationprogress
url: https://developer.apple.com/documentation/coredata/nsmigrationmanager/migrationprogress
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# migrationProgress

*Instance Property*

A number between `0` and `1` that indicates the proportion of completeness of the migration.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var migrationProgress: Float { get }
```

## Discussion

If a migration is not taking place, this property is `1`. You can observe this value using key-value observing.

## See Also

### Monitoring a Migration’s Progress

- [`currentEntityMapping`](currententitymapping.md) — The entity mapping currently being processed.
