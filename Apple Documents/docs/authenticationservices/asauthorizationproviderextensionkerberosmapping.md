---
title: "ASAuthorizationProviderExtensionKerberosMapping"
path: /documentation/authenticationservices/asauthorizationproviderextensionkerberosmapping
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionkerberosmapping
kind: class
module: Authentication Services
platforms: "macOS 13.0+"
---

# ASAuthorizationProviderExtensionKerberosMapping

*Class*

A set of Kerberos mappings that the system login process uses.

**Availability:** macOS 13.0+

```swift
class ASAuthorizationProviderExtensionKerberosMapping
```

## Mentioned in

- [Creating a JSON Web Encryption (JWE) login response](creating-a-json-web-encryption-jwe-login-response.md)

## Overview

This class contains a set of mappings for the sign-on token when importing the Kerberos ticket.

## Topics

### Getting the properties

- [`clientNameKeyName`](asauthorizationproviderextensionkerberosmapping/clientnamekeyname.md) — The key name of the Kerberos client name string.
- [`encryptionKeyTypeKeyName`](asauthorizationproviderextensionkerberosmapping/encryptionkeytypekeyname.md) — The key name of the Kerberos session key type number.
- [`messageBufferKeyName`](asauthorizationproviderextensionkerberosmapping/messagebufferkeyname.md) — The key name of the Base 64-encoded Kerberos AS-REP string.
- [`realmKeyName`](asauthorizationproviderextensionkerberosmapping/realmkeyname.md) — The key name of the Kerberos realm string.
- [`serviceNameKeyName`](asauthorizationproviderextensionkerberosmapping/servicenamekeyname.md) — The key name of the Kerberos service name string.
- [`sessionKeyKeyName`](asauthorizationproviderextensionkerberosmapping/sessionkeykeyname.md) — The key name of the Kerberos session key.
- [`ticketKeyPath`](asauthorizationproviderextensionkerberosmapping/ticketkeypath.md) — The keypath in the response JSON that uses this set of mappings.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Authentication

- [Authentication process](authentication-process.md) — Use a system-supported method to authenticate with an identity provider.
- [Implementing web-based authentication with Platform Single Sign-on](implementing-web-based-authentication.md) — Support modern, phishing-resistant, and flexible authentication methods.
- [Using access keys with Platform Single Sign-on](using-access-keys-with-platform-single-sign-on.md) — Authenticate users with access keys stored in Apple Wallet.
