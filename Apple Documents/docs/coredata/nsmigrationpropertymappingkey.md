---
title: "NSMigrationPropertyMappingKey"
path: /documentation/coredata/nsmigrationpropertymappingkey
url: https://developer.apple.com/documentation/coredata/nsmigrationpropertymappingkey
kind: var
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSMigrationPropertyMappingKey

*Global Variable*

Key for the property mapping object.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
let NSMigrationPropertyMappingKey: String
```

## Discussion

To access this key in a custom value expression string in the Xcode mapping model editor use `$propertyMapping`.

## See Also

### Constants

- [`NSMigrationManagerKey`](nsmigrationmanagerkey.md) — Key for the migration manager.
- [`NSMigrationSourceObjectKey`](nsmigrationsourceobjectkey.md) — Key for the source object.
- [`NSMigrationDestinationObjectKey`](nsmigrationdestinationobjectkey.md) — Key for the destination object.
- [`NSMigrationEntityMappingKey`](nsmigrationentitymappingkey.md) — Key for the entity mapping object.
- [`NSMigrationEntityPolicyKey`](nsmigrationentitypolicykey.md) — Key for the entity migration policy object.
