---
title: "NSInferMappingModelAutomaticallyOption"
path: /documentation/coredata/nsinfermappingmodelautomaticallyoption
url: https://developer.apple.com/documentation/coredata/nsinfermappingmodelautomaticallyoption
kind: var
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSInferMappingModelAutomaticallyOption

*Global Variable*

Key to attempt to create the mapping model automatically.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
let NSInferMappingModelAutomaticallyOption: String
```

## Mentioned in

- [Migrating your data model automatically](migrating-your-data-model-automatically.md)

## Discussion

The corresponding value is an `NSNumber` object. If the [`boolValue`](../foundation/nsnumber/boolvalue.md) of the number is [`true`](../swift/true.md) and the value of the `NSMigratePersistentStoresAutomaticallyOption` is [`true`](../swift/true.md), the coordinator will attempt to infer a mapping model if none can be found.

## See Also

### Constants

- [`NSIgnorePersistentStoreVersioningOption`](nsignorepersistentstoreversioningoption.md) — Key to ignore the built-in versioning provided by Core Data.
- [`NSMigratePersistentStoresAutomaticallyOption`](nsmigratepersistentstoresautomaticallyoption.md) — Key to automatically attempt to migrate versioned stores.
