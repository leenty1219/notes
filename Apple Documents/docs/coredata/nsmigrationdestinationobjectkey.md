---
title: "NSMigrationDestinationObjectKey"
path: /documentation/coredata/nsmigrationdestinationobjectkey
url: https://developer.apple.com/documentation/coredata/nsmigrationdestinationobjectkey
kind: var
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSMigrationDestinationObjectKey

*Global Variable*

Key for the destination object.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
let NSMigrationDestinationObjectKey: String
```

## Discussion

To access this key in a custom value expression string in the Xcode mapping model editor use `$destination`.

## See Also

### Constants

- [`NSMigrationManagerKey`](nsmigrationmanagerkey.md) — Key for the migration manager.
- [`NSMigrationSourceObjectKey`](nsmigrationsourceobjectkey.md) — Key for the source object.
- [`NSMigrationEntityMappingKey`](nsmigrationentitymappingkey.md) — Key for the entity mapping object.
- [`NSMigrationPropertyMappingKey`](nsmigrationpropertymappingkey.md) — Key for the property mapping object.
- [`NSMigrationEntityPolicyKey`](nsmigrationentitypolicykey.md) — Key for the entity migration policy object.
