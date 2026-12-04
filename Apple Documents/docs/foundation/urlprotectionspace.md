---
title: "URLProtectionSpace"
path: /documentation/foundation/urlprotectionspace
url: https://developer.apple.com/documentation/foundation/urlprotectionspace
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLProtectionSpace

*Class*

A server or an area on a server, commonly referred to as a realm, that requires authentication.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class URLProtectionSpace
```

## Overview

A protection space defines a series of matching constraints that determine which credential should be provided. For example, if a request provides your delegate with a [`URLAuthenticationChallenge`](urlauthenticationchallenge.md) object that requests a client username and password, your app should provide the correct username and password for the particular host, port, protocol, and realm, as specified in the challenge’s protection space.

> **Note**
>
>  This class has no designated initializer; its `init` method always returns `nil`. You must initialize this class by calling one of the initialization methods described in Creating a protection space.

## Topics

### Creating a protection space

- [`init(host:port:protocol:realm:authenticationMethod:)`](urlprotectionspace/init(host_port_protocol_realm_authenticationmethod_)~f9f0aa.md) — Creates a protection space object from the given host, port, protocol, realm, and authentication method.
- [`init(proxyHost:port:type:realm:authenticationMethod:)`](urlprotectionspace/init(proxyhost_port_type_realm_authenticationmethod_)~9ca00e.md) — Creates a protection space object representing a proxy server.

### Getting protection space properties

- [`authenticationMethod`](urlprotectionspace/authenticationmethod.md) — The authentication method used by the receiver.
- [`distinguishedNames`](urlprotectionspace/distinguishednames.md) — The acceptable certificate-issuing authorities for client certificate authentication.
- [`host`](urlprotectionspace/host.md) — The receiver’s host.
- [`port`](urlprotectionspace/port.md) — The receiver’s port.
- [`protocol`](urlprotectionspace/protocol.md) — The receiver’s protocol.
- [`proxyType`](urlprotectionspace/proxytype.md) — The receiver’s proxy type.
- [`realm`](urlprotectionspace/realm.md) — The receiver’s authentication realm
- [`receivesCredentialSecurely`](urlprotectionspace/receivescredentialsecurely.md) — A Boolean value that indicates whether the credentials for the protection space can be sent securely.
- [`serverTrust`](urlprotectionspace/servertrust.md) — A representation of the server’s SSL transaction state.

### Identifying protection space properties

- [NSURLProtectionSpace protocol types](nsurlprotectionspace-protocol-types.md) — These constants describe the supported protocols for a protection space, as returned by [`protocol`](urlprotectionspace/protocol.md).
- [NSURLProtectionSpace proxy types](nsurlprotectionspace-proxy-types.md) — These constants describe the supported proxy types used in [`init(proxyHost:port:type:realm:authenticationMethod:)`](urlprotectionspace/init(proxyhost_port_type_realm_authenticationmethod_)~9ca00e.md) and returned by [`proxyType`](urlpro...
- [NSURLProtectionSpace authentication method constants](nsurlprotectionspace-authentication-method-constants.md) — Constants describing known values of the [`authenticationMethod`](urlprotectionspace/authenticationmethod.md) property of a [`URLProtectionSpace`](urlprotectionspace.md).

### Initializers

- [`init(coder:)`](urlprotectionspace/init(coder_)~4dd5ba.md)

### Instance Methods

- [`isProxy()`](urlprotectionspace/isproxy().md)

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
- [`URLCredential`](urlcredential.md) — `A`n authentication credential consisting of information specific to the type of credential and the type of persistent storage to use, if any.
- [`URLCredentialStorage`](urlcredentialstorage.md) — The manager of a shared credentials cache.
