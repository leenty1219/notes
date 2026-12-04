---
title: "ASAuthorizationPlatformPublicKeyCredentialProvider"
path: /documentation/authenticationservices/asauthorizationplatformpublickeycredentialprovider
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationplatformpublickeycredentialprovider
kind: class
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+"
---

# ASAuthorizationPlatformPublicKeyCredentialProvider

*Class*

A mechanism for providing public key credential requests to an app or service with iCloud Keychain.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+

```swift
class ASAuthorizationPlatformPublicKeyCredentialProvider
```

## Mentioned in

- [Supporting passkeys](supporting-passkeys.md)

## Overview

The credential provider accesses public-private key pairs stored in iCloud Keychain for registration or authentication with a relying party. Instantiate this object, passing in the relying party identifier for the credentials.

## Topics

### Creating the provider

- [`init(relyingPartyIdentifier:)`](asauthorizationplatformpublickeycredentialprovider/init(relyingpartyidentifier_)~2cf76e.md) — Creates the object with a relying party identifier.

### Creating the request

- [`relyingPartyIdentifier`](asauthorizationplatformpublickeycredentialprovider/relyingpartyidentifier.md) — The domain name of the service to register or authorize against.
- [`createCredentialAssertionRequest(challenge:)`](asauthorizationplatformpublickeycredentialprovider/createcredentialassertionrequest(challenge_)~dd9232.md) — Creates an assertion request with a challenge.
- [`createCredentialRegistrationRequest(challenge:name:userID:)`](asauthorizationplatformpublickeycredentialprovider/createcredentialregistrationrequest(challenge_name_userid_)~06670e.md) — Creates a registration request with a challenge, name, and user ID.
- [`createCredentialRegistrationRequest(challenge:name:userID:requestStyle:)`](asauthorizationplatformpublickeycredentialprovider/createcredentialregistrationrequest(challenge_name_userid_requeststyle_)~53873a.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`ASAuthorizationProvider`](asauthorizationprovider.md) — An interface that authorization providers must implement.
- [`ASAuthorizationWebBrowserPlatformPublicKeyCredentialProvider`](asauthorizationwebbrowserplatformpublickeycredentialprovider-19bq.md) — A mechanism you use to provide public key credential requests to a browser app.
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

- [`ASAuthorizationSecurityKeyPublicKeyCredentialProvider`](asauthorizationsecuritykeypublickeycredentialprovider.md) — A mechanism for providing public key credential requests to an app or service with a physical security key.
