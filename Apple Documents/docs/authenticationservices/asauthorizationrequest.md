---
title: "ASAuthorizationRequest"
path: /documentation/authenticationservices/asauthorizationrequest
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationrequest
kind: class
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ASAuthorizationRequest

*Class*

A base class for different kinds of authorization requests.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class ASAuthorizationRequest
```

## Overview

Use one of the concrete requests, like [`ASAuthorizationAppleIDRequest`](asauthorizationappleidrequest.md), [`ASAuthorizationPasswordRequest`](asauthorizationpasswordrequest.md), or [`ASAuthorizationSingleSignOnRequest`](asauthorizationsinglesignonrequest.md).

You typically generate one of these using the corresponding provider, which is an instance of [`ASAuthorizationAppleIDProvider`](asauthorizationappleidprovider.md), [`ASAuthorizationPasswordProvider`](asauthorizationpasswordprovider.md), or [`ASAuthorizationSingleSignOnProvider`](asauthorizationsinglesignonprovider.md), respectively.

## Topics

### Inspecting the Provider

- [`provider`](asauthorizationrequest/provider.md) — The provider servicing the request.
- [`ASAuthorizationProvider`](asauthorizationprovider.md) — An interface that authorization providers must implement.

### Initializers

- [`init(coder:)`](asauthorizationrequest/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`ASAuthorizationAccountCreationPlatformPublicKeyCredentialRequest`](asauthorizationaccountcreationplatformpublickeycredentialrequest.md)
- [`ASAuthorizationOpenIDRequest`](asauthorizationopenidrequest.md) — An OpenID authorization request.
- [`ASAuthorizationPasswordRequest`](asauthorizationpasswordrequest.md) — An authorization request that uses credentials stored in the keychain.
- [`ASAuthorizationPlatformPublicKeyCredentialAssertionRequest`](asauthorizationplatformpublickeycredentialassertionrequest.md) — The concrete assertion request type for platform credentials.
- [`ASAuthorizationPlatformPublicKeyCredentialRegistrationRequest`](asauthorizationplatformpublickeycredentialregistrationrequest.md) — The object for registering a new platform public key credential.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialAssertionRequest`](asauthorizationsecuritykeypublickeycredentialassertionrequest.md) — A class that defines the assertion request type for security key credentials.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialRegistrationRequest`](asauthorizationsecuritykeypublickeycredentialregistrationrequest.md) — The object for registering a new security key credential.

### Conforms To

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

### Inspecting requests

- [`authorizationRequests`](asauthorizationcontroller/authorizationrequests.md) — The authorization requests that the controller manages.
- [`customAuthorizationMethods`](asauthorizationcontroller/customauthorizationmethods.md) — An array of custom authorization methods for the user to choose.
