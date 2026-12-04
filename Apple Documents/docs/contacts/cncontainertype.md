---
title: "CNContainerType"
path: /documentation/contacts/cncontainertype
url: https://developer.apple.com/documentation/contacts/cncontainertype
kind: enum
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNContainerType

*Enumeration*

The container may be local on the device or associated with a server account that has contacts.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
enum CNContainerType
```

## Topics

### Constants

- [`CNContainerType.local`](cncontainertype/local.md) — A container for contacts only stored locally on the device.
- [`CNContainerType.exchange`](cncontainertype/exchange.md) — A container for contacts stored in an Exchange folder from an Exchange server.
- [`CNContainerType.cardDAV`](cncontainertype/carddav.md) — A container for contacts stored in an CardDAV server, such as iCloud.
- [`CNContainerType.unassigned`](cncontainertype/unassigned.md) — A container where the system hasn’t assigned the container type.

### Initializers

- [`init(rawValue:)`](cncontainertype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the Container Information

- [`name`](cncontainer/name.md) — The name of the container.
- [`identifier`](cncontainer/identifier.md) — The unique identifier for a contacts container on the device.
- [`type`](cncontainer/type.md) — The type of the container.
