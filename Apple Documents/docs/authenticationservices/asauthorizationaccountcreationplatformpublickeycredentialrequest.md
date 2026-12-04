---
title: "ASAuthorizationAccountCreationPlatformPublicKeyCredentialRequest"
path: /documentation/authenticationservices/asauthorizationaccountcreationplatformpublickeycredentialrequest
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationaccountcreationplatformpublickeycredentialrequest
kind: class
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASAuthorizationAccountCreationPlatformPublicKeyCredentialRequest

*Class*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
@objc class ASAuthorizationAccountCreationPlatformPublicKeyCredentialRequest
```

## Topics

### Instance Properties

- [`acceptedContactIdentifiers`](asauthorizationaccountcreationplatformpublickeycredentialrequest/acceptedcontactidentifiers.md) — An ordered list of contact identifiers that the user can choose from during account creation. The order of this list indicates preference. Exactly one contact identifier from this list will be included in the response.
- [`challenge`](asauthorizationaccountcreationplatformpublickeycredentialrequest/challenge.md) — A single-use challenge to be signed by the created passkey.
- [`relyingPartyIdentifier`](asauthorizationaccountcreationplatformpublickeycredentialrequest/relyingpartyidentifier.md) — The Relying Party to register the passkey with, generally a domain name.
- [`shouldRequestName`](asauthorizationaccountcreationplatformpublickeycredentialrequest/shouldrequestname.md) — Whether to request the user’s name.
- [`userID`](asauthorizationaccountcreationplatformpublickeycredentialrequest/userid.md) — A stable, opaque identifier for the created account. This will be saved as the userID for the created passkey.

### Instance Methods

- [`encode(with:)`](asauthorizationaccountcreationplatformpublickeycredentialrequest/encode(with_)~108736.md)

## Relationships

### Inherits From

- [`ASAuthorizationRequest`](asauthorizationrequest.md) — A base class for different kinds of authorization requests.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
