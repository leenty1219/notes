---
title: "ASAuthorizationPlatformPublicKeyCredentialRegistrationRequest.RequestStyle"
path: /documentation/authenticationservices/asauthorizationplatformpublickeycredentialregistrationrequest/requeststyle-swift.enum
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationplatformpublickeycredentialregistrationrequest/requeststyle-swift.enum
kind: enum
module: Authentication Services
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# ASAuthorizationPlatformPublicKeyCredentialRegistrationRequest.RequestStyle

*Enumeration*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
enum RequestStyle
```

## Topics

### Enumeration Cases

- [`ASAuthorizationPlatformPublicKeyCredentialRegistrationRequest.RequestStyle.conditional`](requeststyle-swift.enum/conditional.md) — Perform a conditional request. This style of request is meant to opportunistically add passkeys to existing password-based accounts, at the discretion of the user’s credential manager. It should be performed shortly after a user has sign...
- [`ASAuthorizationPlatformPublicKeyCredentialRegistrationRequest.RequestStyle.standard`](requeststyle-swift.enum/standard.md) — Perform a request using the standard presentation style. This is the default style.

### Initializers

- [`init(rawValue:)`](requeststyle-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
