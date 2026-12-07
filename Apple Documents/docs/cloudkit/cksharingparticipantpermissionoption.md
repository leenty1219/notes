---
title: "CKSharingParticipantPermissionOption"
path: /documentation/cloudkit/cksharingparticipantpermissionoption
url: https://developer.apple.com/documentation/cloudkit/cksharingparticipantpermissionoption
kind: struct
module: CloudKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# CKSharingParticipantPermissionOption

*Structure*

An object that controls participant permission options.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
struct CKSharingParticipantPermissionOption
```

## Topics

### Creating an access option

- [`init(rawValue:)`](cksharingparticipantpermissionoption/init(rawvalue_)~856649.md) — Creates and initializes a participant permission option object.

### Configuring the options

- [`any`](cksharingparticipantpermissionoption/any.md) — The permission option the system uses to control whether a user can grant read-only or write access.
- [`readOnly`](cksharingparticipantpermissionoption/readonly.md) — The permission option the system uses to control whether a user can grant read-only access.
- [`readWrite`](cksharingparticipantpermissionoption/readwrite.md) — The permission option the system uses to control whether a user can grant write access.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Configuring the options

- [`allowedParticipantAccessOptions`](ckallowedsharingoptions/allowedparticipantaccessoptions.md) — The permission option the system uses to control whether a user can share publicly or privately.
- [`allowedParticipantPermissionOptions`](ckallowedsharingoptions/allowedparticipantpermissionoptions.md) — The permission option the system uses to control whether a user can grant read-only or write access.
- [`CKSharingParticipantAccessOption`](cksharingparticipantaccessoption.md) — An object that controls participant access options.
