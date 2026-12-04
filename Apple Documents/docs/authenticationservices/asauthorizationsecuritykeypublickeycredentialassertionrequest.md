---
title: "ASAuthorizationSecurityKeyPublicKeyCredentialAssertionRequest"
path: /documentation/authenticationservices/asauthorizationsecuritykeypublickeycredentialassertionrequest
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationsecuritykeypublickeycredentialassertionrequest
kind: class
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# ASAuthorizationSecurityKeyPublicKeyCredentialAssertionRequest

*Class*

A class that defines the assertion request type for security key credentials.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
class ASAuthorizationSecurityKeyPublicKeyCredentialAssertionRequest
```

## Mentioned in

- [Supporting Security Key Authentication Using Physical Keys](supporting-security-key-authentication-using-physical-keys.md)

## Overview

Use this class to sign in with an existing credential on a security key.

## Topics

### Getting the properties

- [`allowedCredentials`](asauthorizationsecuritykeypublickeycredentialassertionrequest/allowedcredentials.md) — An array of allowed credentials.

### Instance Properties

- [`appID`](asauthorizationsecuritykeypublickeycredentialassertionrequest/appid.md)
- [`prf`](asauthorizationsecuritykeypublickeycredentialassertionrequest/prf-7pp6b.md)
- [`prf`](asauthorizationsecuritykeypublickeycredentialassertionrequest/prf-99zke.md)

## Relationships

### Inherits From

- [`ASAuthorizationRequest`](asauthorizationrequest.md) — A base class for different kinds of authorization requests.

### Conforms To

- [`ASAuthorizationPublicKeyCredentialAssertionRequest`](asauthorizationpublickeycredentialassertionrequest.md) — An interface for requesting a public key-based credential assertion.
- [`ASAuthorizationWebBrowserSecurityKeyPublicKeyCredentialAssertionRequest`](asauthorizationwebbrowsersecuritykeypublickeycredentialassertionrequest.md) — An interface you use to respond to authentication challenges in a web browser.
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

### Account authentication

- [`ASAuthorizationPublicKeyCredentialAssertion`](asauthorizationpublickeycredentialassertion.md) — An interface for establishing a public key-based assertion.
- [`ASAuthorizationPlatformPublicKeyCredentialAssertion`](asauthorizationplatformpublickeycredentialassertion.md) — A class that represents the platform credential assertion type.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialAssertion`](asauthorizationsecuritykeypublickeycredentialassertion.md) — A class that represents the security key credential assertion type.
- [`ASAuthorizationPublicKeyCredentialAssertionRequest`](asauthorizationpublickeycredentialassertionrequest.md) — An interface for requesting a public key-based credential assertion.
- [`ASAuthorizationPlatformPublicKeyCredentialAssertionRequest`](asauthorizationplatformpublickeycredentialassertionrequest.md) — The concrete assertion request type for platform credentials.
