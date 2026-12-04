---
title: "ASAuthorizationPasswordProvider"
path: /documentation/authenticationservices/asauthorizationpasswordprovider
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpasswordprovider
kind: class
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 15.0+, visionOS 1.0+, watchOS 6.0+"
---

# ASAuthorizationPasswordProvider

*Class*

A mechanism for generating requests to perform keychain credential sharing.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 15.0+, visionOS 1.0+, watchOS 6.0+

```swift
class ASAuthorizationPasswordProvider
```

## Topics

### Creating Requests

- [`createRequest()`](asauthorizationpasswordprovider/createrequest().md) — Creates a new password authorization request.
- [`ASAuthorizationPasswordRequest`](asauthorizationpasswordrequest.md) — An authorization request that uses credentials stored in the keychain.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`ASAuthorizationProvider`](asauthorizationprovider.md) — An interface that authorization providers must implement.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Passwords

- [Password AutoFill](../security/password-autofill.md) — Streamline your app’s login and onboarding procedures.
- [`ASPasswordCredential`](aspasswordcredential.md) — A password credential.
- [Password use in web browsers](password-use-in-web-browsers.md) — Register and authenticate website users by using passwords.
