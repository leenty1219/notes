---
title: "ASCredentialServiceIdentifier.IdentifierType"
path: /documentation/authenticationservices/ascredentialserviceidentifier/identifiertype
url: https://developer.apple.com/documentation/authenticationservices/ascredentialserviceidentifier/identifiertype
kind: enum
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# ASCredentialServiceIdentifier.IdentifierType

*Enumeration*

Possible values for the service identifier type.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
enum IdentifierType
```

## Topics

### Identifier types

- [`ASCredentialServiceIdentifier.IdentifierType.URL`](identifiertype/url.md) — A URL service identifier.
- [`ASCredentialServiceIdentifier.IdentifierType.domain`](identifiertype/domain.md) — A domain service identifier.

### Enumeration Cases

- [`ASCredentialServiceIdentifier.IdentifierType.app`](identifiertype/app.md) — The service identifier represents an App ID. When a service identifier of this type is provided to your extension for saving a password, the ASCredentialServiceIdentifier object will have a non-nil `displayName` property that contains a ...

### Initializers

- [`init(rawValue:)`](identifiertype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Identifying the credential service

- [`identifier`](identifier.md) — A string that names the identified service.
- [`type`](type.md) — The kind of services that the identifier represents.
