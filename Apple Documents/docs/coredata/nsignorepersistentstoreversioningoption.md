---
title: "NSIgnorePersistentStoreVersioningOption"
path: /documentation/coredata/nsignorepersistentstoreversioningoption
url: https://developer.apple.com/documentation/coredata/nsignorepersistentstoreversioningoption
kind: var
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSIgnorePersistentStoreVersioningOption

*Global Variable*

Key to ignore the built-in versioning provided by Core Data.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
let NSIgnorePersistentStoreVersioningOption: String
```

## Discussion

The corresponding value is an `NSNumber` object. If the [`boolValue`](../foundation/nsnumber/boolvalue.md) of the number is [`true`](../swift/true.md), Core Data will not compare the version hashes between the managed object model in the coordinator and the metadata for the loaded store. (It will, however, continue to update the version hash information in the metadata.) This key and corresponding value of [`true`](../swift/true.md) is specified by default for all applications linked on or before OS X v10.4.

## See Also

### Constants

- [`NSMigratePersistentStoresAutomaticallyOption`](nsmigratepersistentstoresautomaticallyoption.md) — Key to automatically attempt to migrate versioned stores.
- [`NSInferMappingModelAutomaticallyOption`](nsinfermappingmodelautomaticallyoption.md) — Key to attempt to create the mapping model automatically.
