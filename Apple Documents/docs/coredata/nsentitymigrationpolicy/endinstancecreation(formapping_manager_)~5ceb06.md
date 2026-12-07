---
title: "endInstanceCreation(forMapping:manager:)"
path: /documentation/coredata/nsentitymigrationpolicy/endinstancecreation(formapping:manager:)
url: https://developer.apple.com/documentation/coredata/nsentitymigrationpolicy/endinstancecreation(formapping:manager:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# endInstanceCreation(forMapping:manager:)

*Instance Method*

Indicates the end of the instance creation stage for the specified entity mapping, and the precursor to the next migration stage.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func endInstanceCreation(forMapping mapping: NSEntityMapping, manager: NSMigrationManager) throws
```

## Parameters

- `mapping`: The mapping object in use.
- `manager`: The migration manager performing the migration.

## Discussion

You can override this method to clean up state from the creation of destination or to prepare state for the creation of relationships.

## See Also

### Customizing Stages of the Mapping Life Cycle

- [`begin(_:with:)`](begin(__with_)~bd21c3.md) — Sets up state information before the start of a given entity mapping.
- [`createDestinationInstances(forSource:in:manager:)`](createdestinationinstances(forsource_in_manager_)~caf07a.md) — Creates the destination instance(s) for a given source instance.
- [`createRelationships(forDestination:in:manager:)`](createrelationships(fordestination_in_manager_)~f5b4d1.md) — Constructs the relationships between the newly-created destination instances.
- [`endRelationshipCreation(forMapping:manager:)`](endrelationshipcreation(formapping_manager_)~a34c7e.md) — Indicates the end of the relationship creation stage for the specified entity mapping.
- [`performCustomValidation(forMapping:manager:)`](performcustomvalidation(formapping_manager_)~4d6b21.md) — Provides the option to perform custom validation on migrated objects during the validation stage of the entity migration policy.
- [`end(_:manager:)`](end(__manager_)~f9b0aa.md) — Performs cleanup at the end of the migration, from any phase of the mapping.
