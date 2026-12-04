---
title: "begin(_:with:)"
path: /documentation/coredata/nsentitymigrationpolicy/begin(_:with:)
url: https://developer.apple.com/documentation/coredata/nsentitymigrationpolicy/begin(_:with:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# begin(_:with:)

*Instance Method*

Sets up state information before the start of a given entity mapping.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func begin(_ mapping: NSEntityMapping, with manager: NSMigrationManager) throws
```

## Parameters

- `mapping`: The mapping object in use.
- `manager`: The migration manager performing the migration.

## Discussion

This method is the precursor to the creation stage. In a custom class, you can implement this method to set up any state information that will be useful for the duration of the migration.

## See Also

### Related Documentation

- [Core Data Model Versioning and Data Migration Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreDataVersioning/Articles/Introduction.html#//apple_ref/doc/uid/TP40004399)

### Customizing Stages of the Mapping Life Cycle

- [`createDestinationInstances(forSource:in:manager:)`](createdestinationinstances(forsource_in_manager_)~caf07a.md) — Creates the destination instance(s) for a given source instance.
- [`endInstanceCreation(forMapping:manager:)`](endinstancecreation(formapping_manager_)~5ceb06.md) — Indicates the end of the instance creation stage for the specified entity mapping, and the precursor to the next migration stage.
- [`createRelationships(forDestination:in:manager:)`](createrelationships(fordestination_in_manager_)~f5b4d1.md) — Constructs the relationships between the newly-created destination instances.
- [`endRelationshipCreation(forMapping:manager:)`](endrelationshipcreation(formapping_manager_)~a34c7e.md) — Indicates the end of the relationship creation stage for the specified entity mapping.
- [`performCustomValidation(forMapping:manager:)`](performcustomvalidation(formapping_manager_)~4d6b21.md) — Provides the option to perform custom validation on migrated objects during the validation stage of the entity migration policy.
- [`end(_:manager:)`](end(__manager_)~f9b0aa.md) — Performs cleanup at the end of the migration, from any phase of the mapping.
