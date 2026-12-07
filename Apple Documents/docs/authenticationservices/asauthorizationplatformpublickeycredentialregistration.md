---
title: "ASAuthorizationPlatformPublicKeyCredentialRegistration"
path: /documentation/authenticationservices/asauthorizationplatformpublickeycredentialregistration
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationplatformpublickeycredentialregistration
kind: class
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+"
---

# ASAuthorizationPlatformPublicKeyCredentialRegistration

*Class*

A newly created platform credential that results from a credential registration request.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+

```swift
class ASAuthorizationPlatformPublicKeyCredentialRegistration
```

## Mentioned in

- [Supporting passkeys](supporting-passkeys.md)

## Overview

Use this class to verify a successful platform authorization request in [`authorizationController(controller:didCompleteWithAuthorization:)`](asauthorizationcontrollerdelegate/authorizationcontroller(controller_didcompletewithauthorization_)~dc018c.md).

## Topics

### Accessing registration properties

- [`attachment`](asauthorizationplatformpublickeycredentialregistration/attachment.md)
- [`largeBlob`](asauthorizationplatformpublickeycredentialregistration/largeblob-5nvj9.md) — The request’s binary large object value.

### Initializers

- [`init(coder:)`](asauthorizationplatformpublickeycredentialregistration/init(coder_)~4dd5ba.md)

### Instance Properties

- [`prf`](asauthorizationplatformpublickeycredentialregistration/prf-3xcqu.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`ASAuthorizationCredential`](asauthorizationcredential.md) — An interface that all credentials share.
- [`ASAuthorizationPublicKeyCredentialRegistration`](asauthorizationpublickeycredentialregistration.md) — An interface that credential registration requests adhere to.
- [`ASPublicKeyCredential`](aspublickeycredential.md) — An interface that defines the properties of the public key.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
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
- [`ASAuthorizationSecurityKeyPublicKeyCredentialRegistration`](asauthorizationsecuritykeypublickeycredentialregistration.md) — A newly created security key credential that results from a credential registration request.
- [`ASAuthorizationPublicKeyCredentialRegistrationRequest`](asauthorizationpublickeycredentialregistrationrequest.md) — An interface that defines properties for a credential registration request.
- [`ASAuthorizationPlatformPublicKeyCredentialRegistrationRequest`](asauthorizationplatformpublickeycredentialregistrationrequest.md) — The object for registering a new platform public key credential.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialRegistrationRequest`](asauthorizationsecuritykeypublickeycredentialregistrationrequest.md) — The object for registering a new security key credential.
