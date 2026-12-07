---
title: "NSPersistentStoreSaveConflictsError"
path: /documentation/coredata/nspersistentstoresaveconflictserror
url: https://developer.apple.com/documentation/coredata/nspersistentstoresaveconflictserror
kind: var
module: Core Data
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# NSPersistentStoreSaveConflictsError

*Global Variable*

Error code to denote that an unresolved merge conflict was encountered during a save. .

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var NSPersistentStoreSaveConflictsError: Int { get }
```

## Discussion

The `NSError` object’s user info dictionary contains the key [`NSPersistentStoreSaveConflictsErrorKey`](nspersistentstoresaveconflictserrorkey.md).

## See Also

### Error codes

- [`NSCoreDataError`](nscoredataerror.md) — An error code that indicates a nonspecific Core Data error.
- [`NSEntityMigrationPolicyError`](nsentitymigrationpolicyerror.md) — An error code that indicates a migration failure during processing of an entity migration policy.
- [`NSExternalRecordImportError`](nsexternalrecordimporterror.md) — Error code to denote a general error encountered while importing external records.
- [`NSInferredMappingModelError`](nsinferredmappingmodelerror.md) — Error code to denote a problem with the creation of an inferred mapping model.
- [`NSManagedObjectConstraintMergeError`](nsmanagedobjectconstraintmergeerror.md) — Error code to denote a problem with the merging of instances of a managed object.
- [`NSManagedObjectConstraintValidationError`](nsmanagedobjectconstraintvalidationerror.md) — Error code to denote a problem with the validation of a managed object.
- [`NSManagedObjectContextLockingError`](nsmanagedobjectcontextlockingerror.md) — Error code to denote an inability to acquire a lock in a managed object context.
- [`NSManagedObjectExternalRelationshipError`](nsmanagedobjectexternalrelationshiperror.md) — Error code to denote that an object being saved has a relationship containing an object from another store.
- [`NSManagedObjectMergeError`](nsmanagedobjectmergeerror.md) — Error code to denote that a merge policy failed—Core Data is unable to complete merging.
- [`NSManagedObjectModelReferenceNotFoundError`](nsmanagedobjectmodelreferencenotfounderror.md) — An error code that indicates Core Data isn’t able to find or instantiate the referenced object model.
- [`NSManagedObjectReferentialIntegrityError`](nsmanagedobjectreferentialintegrityerror.md) — Error code to denote an attempt to fire a fault pointing to an object that does not exist.
- [`NSManagedObjectValidationError`](nsmanagedobjectvalidationerror.md) — Error code to denote a generic validation error.
- [`NSMigrationCancelledError`](nsmigrationcancellederror.md) — Error code to denote that migration failed due to manual cancellation.
- [`NSMigrationConstraintViolationError`](nsmigrationconstraintviolationerror.md) — Error code to denote a problem with the validation of a managed object during a migration.
- [`NSMigrationError`](nsmigrationerror.md) — Error code to denote a general migration error.
