---
title: "createDestinationInstances(forSource:in:manager:)"
path: /documentation/coredata/nsentitymigrationpolicy/createdestinationinstances(forsource:in:manager:)
url: https://developer.apple.com/documentation/coredata/nsentitymigrationpolicy/createdestinationinstances(forsource:in:manager:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# createDestinationInstances(forSource:in:manager:)

*Instance Method*

Creates the destination instance(s) for a given source instance.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func createDestinationInstances(forSource sInstance: NSManagedObject, in mapping: NSEntityMapping, manager: NSMigrationManager) throws
```

## Parameters

- `sInstance`: The source instance for which to create destination instances.
- `mapping`: The mapping object in use.
- `manager`: The migration manager performing the migration.

## Discussion

This method is invoked by the migration manager on each source instance (as specified by the [`sourceExpression`](../nsentitymapping/sourceexpression.md) in the mapping) to create the corresponding destination instance(s). It also associates the source and destination instances by calling `NSMigrationManager`’s [`associate(sourceInstance:withDestinationInstance:for:)`](../nsmigrationmanager/associate(sourceinstance_withdestinationinstance_for_)~583954.md) method.

### Special Considerations

If you override this method and do not invoke `super`, you must invoke `NSMigrationManager`’s [`associate(sourceInstance:withDestinationInstance:for:)`](../nsmigrationmanager/associate(sourceinstance_withdestinationinstance_for_)~583954.md) to associate the source and destination instances as required. .

## See Also

### Customizing Stages of the Mapping Life Cycle

- [`begin(_:with:)`](begin(__with_)~bd21c3.md) — Sets up state information before the start of a given entity mapping.
- [`endInstanceCreation(forMapping:manager:)`](endinstancecreation(formapping_manager_)~5ceb06.md) — Indicates the end of the instance creation stage for the specified entity mapping, and the precursor to the next migration stage.
- [`createRelationships(forDestination:in:manager:)`](createrelationships(fordestination_in_manager_)~f5b4d1.md) — Constructs the relationships between the newly-created destination instances.
- [`endRelationshipCreation(forMapping:manager:)`](endrelationshipcreation(formapping_manager_)~a34c7e.md) — Indicates the end of the relationship creation stage for the specified entity mapping.
- [`performCustomValidation(forMapping:manager:)`](performcustomvalidation(formapping_manager_)~4d6b21.md) — Provides the option to perform custom validation on migrated objects during the validation stage of the entity migration policy.
- [`end(_:manager:)`](end(__manager_)~f9b0aa.md) — Performs cleanup at the end of the migration, from any phase of the mapping.
