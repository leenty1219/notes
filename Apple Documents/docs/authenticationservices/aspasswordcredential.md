---
title: "ASPasswordCredential"
path: /documentation/authenticationservices/aspasswordcredential
url: https://developer.apple.com/documentation/authenticationservices/aspasswordcredential
kind: class
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 15.0+, visionOS 1.0+, watchOS 6.0+"
---

# ASPasswordCredential

*Class*

A password credential.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 15.0+, visionOS 1.0+, watchOS 6.0+

```swift
class ASPasswordCredential
```

## Topics

### Creating a credential

- [`init(user:password:)`](aspasswordcredential/init(user_password_)~b18f5e.md) — Initializes a password credential.

### Accessing the username and password

- [`user`](aspasswordcredential/user.md) — The user for a password credential object.
- [`password`](aspasswordcredential/password.md) — The password for a password credential object.

### Initializers

- [`init(coder:)`](aspasswordcredential/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`ASAuthorizationCredential`](asauthorizationcredential.md) — An interface that all credentials share.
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

### Passwords

- [Password AutoFill](../security/password-autofill.md) — Streamline your app’s login and onboarding procedures.
- [`ASAuthorizationPasswordProvider`](asauthorizationpasswordprovider.md) — A mechanism for generating requests to perform keychain credential sharing.
- [Password use in web browsers](password-use-in-web-browsers.md) — Register and authenticate website users by using passwords.
