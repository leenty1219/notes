---
title: "NSMigrationEntityPolicyKey"
path: /documentation/coredata/nsmigrationentitypolicykey
url: https://developer.apple.com/documentation/coredata/nsmigrationentitypolicykey
kind: var
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSMigrationEntityPolicyKey

*Global Variable*

Key for the entity migration policy object.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
let NSMigrationEntityPolicyKey: String
```

## Discussion

To access this key in a custom value expression string in the Xcode mapping model editor use `$entityPolicy`.

## See Also

### Constants

- [`NSMigrationManagerKey`](nsmigrationmanagerkey.md) — Key for the migration manager.
- [`NSMigrationSourceObjectKey`](nsmigrationsourceobjectkey.md) — Key for the source object.
- [`NSMigrationDestinationObjectKey`](nsmigrationdestinationobjectkey.md) — Key for the destination object.
- [`NSMigrationEntityMappingKey`](nsmigrationentitymappingkey.md) — Key for the entity mapping object.
- [`NSMigrationPropertyMappingKey`](nsmigrationpropertymappingkey.md) — Key for the property mapping object.
