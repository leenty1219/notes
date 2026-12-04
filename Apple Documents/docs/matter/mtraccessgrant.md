---
title: "MTRAccessGrant"
path: /documentation/matter/mtraccessgrant
url: https://developer.apple.com/documentation/matter/mtraccessgrant
kind: class
module: Matter
platforms: "iOS 17.6+, iPadOS 17.6+, Mac Catalyst 17.6+, macOS 14.6+, tvOS 17.6+, visionOS 1.0+, watchOS 10.6+"
---

# MTRAccessGrant

*Class*

**Availability:** iOS 17.6+, iPadOS 17.6+, Mac Catalyst 17.6+, macOS 14.6+, tvOS 17.6+, visionOS 1.0+, watchOS 10.6+

```swift
class MTRAccessGrant
```

## Topics

### Initializers

- [`init(forAllNodesWith:)`](mtraccessgrant/init(forallnodeswith_)~d0bcc9.md)
- [`init(forCASEAuthenticatedTag:privilege:)`](mtraccessgrant/init(forcaseauthenticatedtag_privilege_)~a7afe8.md)
- [`init(forGroupID:privilege:)`](mtraccessgrant/init(forgroupid_privilege_)~fe4e47.md)
- [`init(forNodeID:privilege:)`](mtraccessgrant/init(fornodeid_privilege_)~e30418.md)
- [`init(forAllNodesWithPrivilege:)`](mtraccessgrant/init(forallnodeswithprivilege_)~1c41dd.md)

### Instance Properties

- [`authenticationMode`](mtraccessgrant/authenticationmode.md)
- [`grantedPrivilege`](mtraccessgrant/grantedprivilege.md)
- [`subjectID`](mtraccessgrant/subjectid.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
