---
title: "URLCredential"
path: /documentation/foundation/urlcredential
url: https://developer.apple.com/documentation/foundation/urlcredential
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLCredential

*Class*

`A`n authentication credential consisting of information specific to the type of credential and the type of persistent storage to use, if any.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class URLCredential
```

## Mentioned in

- [Performing manual server trust authentication](performing-manual-server-trust-authentication.md)

## Overview

The URL Loading System supports password-based user credentials, certificate-based user credentials, and certificate-based server credentials.

When you create a credential, you can specify it for a single request, persist it temporarily (until your app quits), or persist it permanently. Permanent persistence can be local persistence in the keychain, or synchronized persistence across the user’s devices, based on their Apple ID.

> **Note**
>
>  Permanent storage of credentials is only available for password-based credentials. TLS credentials are never stored permanently by [`URLCredentialStorage`](urlcredentialstorage.md). In general, use for-session persistence for TLS credentials.

## Topics

### Creating a credential

- [`init(forTrust:)`](urlcredential/init(fortrust_)~aeafaa.md) — Creates a URL credential instance for server trust authentication with a given accepted trust.
- [`init(identity:certificates:persistence:)`](urlcredential/init(identity_certificates_persistence_)~de218a.md) — Creates a URL credential instance for resolving a client certificate authentication challenge.
- [`init(trust:)`](urlcredential/init(trust_)~6a3ebc.md) — Creates a URL credential instance for server trust authentication, initialized with a accepted trust.
- [`init(user:password:persistence:)`](urlcredential/init(user_password_persistence_)~6a51e6.md) — Creates a URL credential instance initialized with a given user name and password, using a given persistence setting.
- [`URLCredential.Persistence`](urlcredential/persistence-swift.enum.md) — Constants that specify how long the credential will be kept.

### Getting credential properties

- [`user`](urlcredential/user.md) — The credential’s user name.
- [`certificates`](urlcredential/certificates.md) — The intermediate certificates of the credential, if it is a client certificate credential.
- [`hasPassword`](urlcredential/haspassword.md) — A Boolean value that indicates whether the credential has a password.
- [`password`](urlcredential/password.md) — The credential’s password.
- [`identity`](urlcredential/identity.md) — The identity of this credential if it is a client certificate credential.
- [`persistence`](urlcredential/persistence-swift.property.md) — The credential’s persistence setting.
- [`URLCredential.Persistence`](urlcredential/persistence-swift.enum.md) — Constants that specify how long the credential will be kept.

### Initializers

- [`init(coder:)`](urlcredential/init(coder_)~4dd5ba.md)

### Default Implementations

- [NSURLCredential Implementations](urlcredential/nsurlcredential-implementations.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Authentication and credentials

- [Handling an authentication challenge](handling-an-authentication-challenge.md) — Respond appropriately when a server demands authentication for a URL request.
- [`URLAuthenticationChallenge`](urlauthenticationchallenge.md) — A challenge from a server requiring authentication from the client.
- [`URLCredentialStorage`](urlcredentialstorage.md) — The manager of a shared credentials cache.
- [`URLProtectionSpace`](urlprotectionspace.md) — A server or an area on a server, commonly referred to as a realm, that requires authentication.
