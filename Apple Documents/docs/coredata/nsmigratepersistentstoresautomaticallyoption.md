---
title: "NSMigratePersistentStoresAutomaticallyOption"
path: /documentation/coredata/nsmigratepersistentstoresautomaticallyoption
url: https://developer.apple.com/documentation/coredata/nsmigratepersistentstoresautomaticallyoption
kind: var
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSMigratePersistentStoresAutomaticallyOption

*Global Variable*

Key to automatically attempt to migrate versioned stores.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
let NSMigratePersistentStoresAutomaticallyOption: String
```

## Mentioned in

- [Migrating your data model automatically](migrating-your-data-model-automatically.md)

## Discussion

The corresponding value is an `NSNumber` object. If the [`boolValue`](../foundation/nsnumber/boolvalue.md) of the number is [`true`](../swift/true.md) and if the version hash information for the added store is determined to be incompatible with the model for the coordinator, Core Data will attempt to locate the source and mapping models in the application bundles, and perform a migration.

## See Also

### Constants

- [`NSIgnorePersistentStoreVersioningOption`](nsignorepersistentstoreversioningoption.md) — Key to ignore the built-in versioning provided by Core Data.
- [`NSInferMappingModelAutomaticallyOption`](nsinfermappingmodelautomaticallyoption.md) — Key to attempt to create the mapping model automatically.
