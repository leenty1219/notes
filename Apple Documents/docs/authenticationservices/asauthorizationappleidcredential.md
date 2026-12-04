---
title: "ASAuthorizationAppleIDCredential"
path: /documentation/authenticationservices/asauthorizationappleidcredential
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationappleidcredential
kind: class
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ASAuthorizationAppleIDCredential

*Class*

A credential that results from a successful Apple ID authentication.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class ASAuthorizationAppleIDCredential
```

## Topics

### Identifying a User

- [`identityToken`](asauthorizationappleidcredential/identitytoken.md) — A JSON Web Token (JWT) that securely communicates information about the user to the app.
- [`authorizationCode`](asauthorizationappleidcredential/authorizationcode.md) — A token that the app uses to interact with the server.
- [`state`](asauthorizationappleidcredential/state.md) — An arbitrary string that your app provides to the request that generates the credential.
- [`user`](asauthorizationappleidcredential/user.md) — An identifier for the authenticated user.

### Getting Contact Information

- [`authorizedScopes`](asauthorizationappleidcredential/authorizedscopes.md) — The contact information the user authorized your app to access.
- [`fullName`](asauthorizationappleidcredential/fullname.md) — The user’s full name from their Apple ID or a user-submitted value provided from the Sign in with Apple UI.
- [`email`](asauthorizationappleidcredential/email.md) — The user’s email address.

### Detecting User Characteristics

- [`realUserStatus`](asauthorizationappleidcredential/realuserstatus.md) — A value that indicates whether the user appears to be a real person.
- [`ASUserDetectionStatus`](asuserdetectionstatus.md) — Possible values for the real user indicator.

### Instance Properties

- [`userAgeRange`](asauthorizationappleidcredential/useragerange.md)

### Initializers

- [`init(coder:)`](asauthorizationappleidcredential/init(coder_)~4dd5ba.md)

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

### Sign In with Apple

- [Implementing User Authentication with Sign in with Apple](implementing-user-authentication-with-sign-in-with-apple.md) — Provide a way for users of your app to set up an account and start using your services.
- [Simplifying User Authentication in a tvOS App](simplifying-user-authentication-in-a-tvos-app.md) — Build a fluid sign-in experience for your tvOS apps using AuthenticationServices.
- [`SignInWithAppleButton`](signinwithapplebutton.md) — A SwiftUI view that creates the Sign in with Apple button for display.
- [`Sign in with Apple Entitlement`](../bundleresources/entitlements/com.apple.developer.applesignin.md) — An entitlement that lets your app use Sign in with Apple.
- [`ASAuthorizationAppleIDProvider`](asauthorizationappleidprovider.md) — A mechanism for generating requests to authenticate users based on their Apple ID.
