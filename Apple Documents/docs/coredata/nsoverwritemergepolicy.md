---
title: "NSOverwriteMergePolicy"
path: /documentation/coredata/nsoverwritemergepolicy
url: https://developer.apple.com/documentation/coredata/nsoverwritemergepolicy
kind: var
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSOverwriteMergePolicy

*Global Variable*

A merge policy that overwrites the entire stored object.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var NSOverwriteMergePolicy: AnyObject
```

## Discussion

This policy merges conflicts between the persistent store’s version of the object and the current in-memory version by saving the entire in-memory object to the persistent store.

## See Also

### Policies

- [`NSErrorMergePolicy`](nserrormergepolicy.md) — The default merge policy for all managed object contexts.
- [`NSMergeByPropertyStoreTrumpMergePolicy`](nsmergebypropertystoretrumpmergepolicy.md) — A property-based merge policy that applies external changes.
- [`NSMergeByPropertyObjectTrumpMergePolicy`](nsmergebypropertyobjecttrumpmergepolicy.md) — A property-based merge policy that applies in-memory changes.
- [`NSRollbackMergePolicy`](nsrollbackmergepolicy.md) — A merge policy that discards unsaved changes.
- [`NSMergePolicyType`](nsmergepolicytype.md) — Constants that define merge policy types.
