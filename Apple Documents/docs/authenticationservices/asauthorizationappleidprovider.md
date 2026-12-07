---
title: "ASAuthorizationAppleIDProvider"
path: /documentation/authenticationservices/asauthorizationappleidprovider
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationappleidprovider
kind: class
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ASAuthorizationAppleIDProvider

*Class*

A mechanism for generating requests to authenticate users based on their Apple ID.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class ASAuthorizationAppleIDProvider
```

## Overview

You use a provider to create a request ([`ASAuthorizationAppleIDRequest`](asauthorizationappleidrequest.md)), which you then use to initialize a controller ([`ASAuthorizationController`](asauthorizationcontroller.md)) that performs the request:

```swift
let provider = ASAuthorizationAppleIDProvider()
let request = provider.createRequest()
let controller = ASAuthorizationController(authorizationRequests: [request])
```

On success, the controller’s delegate receives an authorization ([`ASAuthorization`](asauthorization.md)) containing a credential ([`ASAuthorizationAppleIDCredential`](asauthorizationappleidcredential.md)) that has an opaque [`user`](asauthorizationappleidcredential/user.md) identifier. You can use that identifier to later check the user’s credential state—for example, to see if authorization has been revoked—by calling the [`getCredentialState(forUserID:completion:)`](asauthorizationappleidprovider/getcredentialstate(foruserid_completion_)~e566dd.md) method:

```swift
let user = authorization.credential.user
provider.getCredentialState(forUserID: user) { state, error in
    // Check for error and examine the state.
}
```

## Topics

### Offering Sign In with Apple

- [`ASAuthorizationAppleIDButton`](asauthorizationappleidbutton.md) — A control you add to your interface that enables users to initiate the Sign In with Apple flow.
- [`WKInterfaceAuthorizationAppleIDButton`](../watchkit/wkinterfaceauthorizationappleidbutton.md) — A button that you can use to trigger a Sign in with Apple request.

### Creating Requests

- [`createRequest()`](asauthorizationappleidprovider/createrequest().md) — Creates a new Apple ID authorization request.
- [`ASAuthorizationAppleIDRequest`](asauthorizationappleidrequest.md) — An OpenID authorization request that relies on the user’s Apple ID.
- [`ASAuthorizationOpenIDRequest`](asauthorizationopenidrequest.md) — An OpenID authorization request.

### Getting State

- [`getCredentialState(forUserID:completion:)`](asauthorizationappleidprovider/getcredentialstate(foruserid_completion_)~e566dd.md) — Returns the credential state for the given user in a completion handler.
- [`ASAuthorizationAppleIDProvider.CredentialState`](asauthorizationappleidprovider/credentialstate.md) — Possible values for the credential state of a user.
- [`credentialRevokedNotification`](asauthorizationappleidprovider/credentialrevokednotification.md) — A notification that indicates the user’s credentials have been revoked and they should be signed out.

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

### Sign In with Apple

- [Implementing User Authentication with Sign in with Apple](implementing-user-authentication-with-sign-in-with-apple.md) — Provide a way for users of your app to set up an account and start using your services.
- [Simplifying User Authentication in a tvOS App](simplifying-user-authentication-in-a-tvos-app.md) — Build a fluid sign-in experience for your tvOS apps using AuthenticationServices.
- [`SignInWithAppleButton`](signinwithapplebutton.md) — A SwiftUI view that creates the Sign in with Apple button for display.
- [`Sign in with Apple Entitlement`](../bundleresources/entitlements/com.apple.developer.applesignin.md) — An entitlement that lets your app use Sign in with Apple.
- [`ASAuthorizationAppleIDCredential`](asauthorizationappleidcredential.md) — A credential that results from a successful Apple ID authentication.
