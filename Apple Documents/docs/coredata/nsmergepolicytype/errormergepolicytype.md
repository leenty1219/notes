---
title: "NSMergePolicyType.errorMergePolicyType"
path: /documentation/coredata/nsmergepolicytype/errormergepolicytype
url: https://developer.apple.com/documentation/coredata/nsmergepolicytype/errormergepolicytype
kind: case
module: Core Data
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# NSMergePolicyType.errorMergePolicyType

*Case*

The default merge policy for all managed object contexts.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case errorMergePolicyType
```

## Discussion

If a save fails because of conflicting objects, you can find the IDs of those objects in error’s `userInfo` dictionary. Use the [`NSInsertedObjectsKey`](../nsinsertedobjectskey.md) and [`NSUpdatedObjectsKey`](../nsupdatedobjectskey.md) keys to extract the object IDs.

## See Also

### Policies

- [`NSMergePolicyType.mergeByPropertyStoreTrumpMergePolicyType`](mergebypropertystoretrumpmergepolicytype.md) — A property-based merge policy that applies external changes.
- [`NSMergePolicyType.mergeByPropertyObjectTrumpMergePolicyType`](mergebypropertyobjecttrumpmergepolicytype.md) — A property-based merge policy that applies in-memory changes.
- [`NSMergePolicyType.overwriteMergePolicyType`](overwritemergepolicytype.md) — A merge policy type that overwrites the entire stored object.
- [`NSMergePolicyType.rollbackMergePolicyType`](rollbackmergepolicytype.md) — A merge policy that discards unsaved changes.
