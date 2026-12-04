---
title: "ASAuthorizationPlatformPublicKeyCredentialRegistrationRequest"
path: /documentation/authenticationservices/asauthorizationplatformpublickeycredentialregistrationrequest
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationplatformpublickeycredentialregistrationrequest
kind: class
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+"
---

# ASAuthorizationPlatformPublicKeyCredentialRegistrationRequest

*Class*

The object for registering a new platform public key credential.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+

```swift
class ASAuthorizationPlatformPublicKeyCredentialRegistrationRequest
```

## Mentioned in

- [Supporting passkeys](supporting-passkeys.md)

## Overview

Create an instance of this class when registering for a new credential using platform authorization.

## Topics

### Accessing request properties

- [`largeBlob`](asauthorizationplatformpublickeycredentialregistrationrequest/largeblob-5ismm.md) — The request’s binary large object value.

### Instance Properties

- [`prf`](asauthorizationplatformpublickeycredentialregistrationrequest/prf-3d9iw.md)
- [`requestStyle`](asauthorizationplatformpublickeycredentialregistrationrequest/requeststyle-swift.property.md)

### Enumerations

- [`ASAuthorizationPlatformPublicKeyCredentialRegistrationRequest.RequestStyle`](asauthorizationplatformpublickeycredentialregistrationrequest/requeststyle-swift.enum.md)

## Relationships

### Inherits From

- [`ASAuthorizationRequest`](asauthorizationrequest.md) — A base class for different kinds of authorization requests.

### Conforms To

- [`ASAuthorizationPublicKeyCredentialRegistrationRequest`](asauthorizationpublickeycredentialregistrationrequest.md) — An interface that defines properties for a credential registration request.
- [`ASAuthorizationWebBrowserPlatformPublicKeyCredentialRegistrationRequest`](asauthorizationwebbrowserplatformpublickeycredentialregistrationrequest.md) — An interface you use to respond to passkey-creation challenges in a web browser.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Account registration

- [`ASAuthorizationPublicKeyCredentialRegistration`](asauthorizationpublickeycredentialregistration.md) — An interface that credential registration requests adhere to.
- [`ASAuthorizationPlatformPublicKeyCredentialRegistration`](asauthorizationplatformpublickeycredentialregistration.md) — A newly created platform credential that results from a credential registration request.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialRegistration`](asauthorizationsecuritykeypublickeycredentialregistration.md) — A newly created security key credential that results from a credential registration request.
- [`ASAuthorizationPublicKeyCredentialRegistrationRequest`](asauthorizationpublickeycredentialregistrationrequest.md) — An interface that defines properties for a credential registration request.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialRegistrationRequest`](asauthorizationsecuritykeypublickeycredentialregistrationrequest.md) — The object for registering a new security key credential.
