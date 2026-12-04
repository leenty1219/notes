---
title: "ASImportableExtension.Shared.SharingAccessor"
path: /documentation/authenticationservices/asimportableextension/shared/sharingaccessor
url: https://developer.apple.com/documentation/authenticationservices/asimportableextension/shared/sharingaccessor
kind: struct
module: Authentication Services
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+"
---

# ASImportableExtension.Shared.SharingAccessor

*Structure*

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+

```swift
struct SharingAccessor
```

## Topics

### Initializers

- [`init(type:accountID:name:permissions:)`](sharingaccessor/init(type_accountid_name_permissions_)~673b5b.md)

### Instance Properties

- [`accountID`](sharingaccessor/accountid.md) — The ID of the account that has been granted access to this shared entity.
- [`name`](sharingaccessor/name.md) — The name of the accessor’s account.
- [`permissions`](sharingaccessor/permissions.md) — The permissions given to this accessor.
- [`type`](sharingaccessor/type.md) — The type of accessor.

### Enumerations

- [`ASImportableExtension.Shared.SharingAccessor.AccessorType`](sharingaccessor/accessortype.md)
- [`ASImportableExtension.Shared.SharingAccessor.Permission`](sharingaccessor/permission.md)

## Relationships

### Conforms To

- [`Decodable`](../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
