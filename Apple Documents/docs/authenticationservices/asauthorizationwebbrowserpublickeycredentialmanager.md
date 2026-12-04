---
title: "ASAuthorizationWebBrowserPublicKeyCredentialManager"
path: /documentation/authenticationservices/asauthorizationwebbrowserpublickeycredentialmanager
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowserpublickeycredentialmanager
kind: class
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.4+, macOS 13.3+"
---

# ASAuthorizationWebBrowserPublicKeyCredentialManager

*Class*

A class that you use to request access to a person’s passkeys in a web browser, and that reports on the access status.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.4+, macOS 13.3+

```swift
class ASAuthorizationWebBrowserPublicKeyCredentialManager
```

## Mentioned in

- [Authenticating people by using passkeys in browser apps](authenticating-people-by-using-passkeys-in-browser-apps.md)

## Topics

### Creating credential managers

- [`init()`](asauthorizationwebbrowserpublickeycredentialmanager/init().md) — Initializes a credential manager.

### Requesting access to passkeys

- [`authorizationStateForPlatformCredentials`](asauthorizationwebbrowserpublickeycredentialmanager/authorizationstateforplatformcredentials.md) — Returns a value that indicates whether the browser app has access to a person’s passkeys.
- [`requestAuthorizationForPublicKeyCredentials(_:)`](asauthorizationwebbrowserpublickeycredentialmanager/requestauthorizationforpublickeycredentials(__)~a357e3.md) — Requests a person’s permission to use their passkeys.
- [`ASAuthorizationWebBrowserPublicKeyCredentialManager.AuthorizationState`](asauthorizationwebbrowserpublickeycredentialmanager/authorizationstate.md) — An enumeration of values that indicate whether the browser app has access to a person’s passkeys.

### Using passkeys

- [`platformCredentials(forRelyingParty:)`](asauthorizationwebbrowserpublickeycredentialmanager/platformcredentials(forrelyingparty_)~f42f6d.md) — Gets a list of passkeys available for authenticating with the given relying party.
- [`ASAuthorizationWebBrowserPlatformPublicKeyCredential`](asauthorizationwebbrowserplatformpublickeycredential-swift.struct.md) — A structure that describes a passkey stored in the keychain, or managed by a third-party credential manager.

### Type Properties

- [`isDeviceConfiguredForPasskeys`](asauthorizationwebbrowserpublickeycredentialmanager/isdeviceconfiguredforpasskeys.md)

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
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Website authorization

- [Authenticating people by using passkeys in browser apps](authenticating-people-by-using-passkeys-in-browser-apps.md) — Provide a secure and convenient alternative to passwords.
