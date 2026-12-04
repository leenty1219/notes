---
title: "ASAuthorizationSecurityKeyPublicKeyCredentialProvider"
path: /documentation/authenticationservices/asauthorizationsecuritykeypublickeycredentialprovider
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationsecuritykeypublickeycredentialprovider
kind: class
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# ASAuthorizationSecurityKeyPublicKeyCredentialProvider

*Class*

A mechanism for providing public key credential requests to an app or service with a physical security key.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
class ASAuthorizationSecurityKeyPublicKeyCredentialProvider
```

## Mentioned in

- [Supporting Security Key Authentication Using Physical Keys](supporting-security-key-authentication-using-physical-keys.md)

## Overview

The credential provider accesses public-private key pairs stored on a physical security key for registration or authentication with a relying party. Instantiate this object, passing in the relying party identifier for the credentials.

## Topics

### Creating the provider

- [`init(relyingPartyIdentifier:)`](asauthorizationsecuritykeypublickeycredentialprovider/init(relyingpartyidentifier_)~2cf76e.md) — Creates the object with a relying party identifier.

### Creating the request

- [`relyingPartyIdentifier`](asauthorizationsecuritykeypublickeycredentialprovider/relyingpartyidentifier.md) — The domain name of the service to authorize against.
- [`createCredentialAssertionRequest(challenge:)`](asauthorizationsecuritykeypublickeycredentialprovider/createcredentialassertionrequest(challenge_)~dd9232.md) — Creates an assertion request with a challenge.
- [`createCredentialRegistrationRequest(challenge:displayName:name:userID:)`](asauthorizationsecuritykeypublickeycredentialprovider/createcredentialregistrationrequest(challenge_displayname_name_userid_)~8f0184.md) — Creates a registration request with a challenge, display name, and user ID.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`ASAuthorizationProvider`](asauthorizationprovider.md) — An interface that authorization providers must implement.
- [`ASAuthorizationWebBrowserSecurityKeyPublicKeyCredentialProvider`](asauthorizationwebbrowsersecuritykeypublickeycredentialprovider-8xc1s.md) — A protocol for creating passkey requests.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Credential providers

- [`ASAuthorizationPlatformPublicKeyCredentialProvider`](asauthorizationplatformpublickeycredentialprovider.md) — A mechanism for providing public key credential requests to an app or service with iCloud Keychain.
