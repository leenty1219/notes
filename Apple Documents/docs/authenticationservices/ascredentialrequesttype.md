---
title: "ASCredentialRequestType"
path: /documentation/authenticationservices/ascredentialrequesttype
url: https://developer.apple.com/documentation/authenticationservices/ascredentialrequesttype
kind: enum
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# ASCredentialRequestType

*Enumeration*

An enumeration that identifies different types of credentials that apps and websites can request.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
enum ASCredentialRequestType
```

## Topics

### Credential types

- [`ASCredentialRequestType.passkeyAssertion`](ascredentialrequesttype/passkeyassertion.md) — The app or website is requesting a passkey assertion credential.
- [`ASCredentialRequestType.passkeyRegistration`](ascredentialrequesttype/passkeyregistration.md) — The app or website is requesting a passkey registration credential.
- [`ASCredentialRequestType.password`](ascredentialrequesttype/password.md) — The app or website is requesting a password credential.
- [`ASCredentialRequestType.oneTimeCode`](ascredentialrequesttype/onetimecode.md) — The app or website is requesting a one-time passcode.

### Initializers

- [`init(rawValue:)`](ascredentialrequesttype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Identifying the requested credential type

- [`type`](ascredentialrequest/type.md) — The type of credential used for this request.
