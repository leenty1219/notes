---
title: "NSMergePolicyType"
path: /documentation/coredata/nsmergepolicytype
url: https://developer.apple.com/documentation/coredata/nsmergepolicytype
kind: enum
module: Core Data
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# NSMergePolicyType

*Enumeration*

Constants that define merge policy types.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum NSMergePolicyType
```

## Topics

### Policies

- [`NSMergePolicyType.errorMergePolicyType`](nsmergepolicytype/errormergepolicytype.md) — The default merge policy for all managed object contexts.
- [`NSMergePolicyType.mergeByPropertyStoreTrumpMergePolicyType`](nsmergepolicytype/mergebypropertystoretrumpmergepolicytype.md) — A property-based merge policy that applies external changes.
- [`NSMergePolicyType.mergeByPropertyObjectTrumpMergePolicyType`](nsmergepolicytype/mergebypropertyobjecttrumpmergepolicytype.md) — A property-based merge policy that applies in-memory changes.
- [`NSMergePolicyType.overwriteMergePolicyType`](nsmergepolicytype/overwritemergepolicytype.md) — A merge policy type that overwrites the entire stored object.
- [`NSMergePolicyType.rollbackMergePolicyType`](nsmergepolicytype/rollbackmergepolicytype.md) — A merge policy that discards unsaved changes.

### Initializers

- [`init(rawValue:)`](nsmergepolicytype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Policies

- [`NSErrorMergePolicy`](nserrormergepolicy.md) — The default merge policy for all managed object contexts.
- [`NSMergeByPropertyStoreTrumpMergePolicy`](nsmergebypropertystoretrumpmergepolicy.md) — A property-based merge policy that applies external changes.
- [`NSMergeByPropertyObjectTrumpMergePolicy`](nsmergebypropertyobjecttrumpmergepolicy.md) — A property-based merge policy that applies in-memory changes.
- [`NSOverwriteMergePolicy`](nsoverwritemergepolicy.md) — A merge policy that overwrites the entire stored object.
- [`NSRollbackMergePolicy`](nsrollbackmergepolicy.md) — A merge policy that discards unsaved changes.
