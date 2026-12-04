---
title: "ASAuthorizationOpenIDRequest"
path: /documentation/authenticationservices/asauthorizationopenidrequest
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationopenidrequest
kind: class
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ASAuthorizationOpenIDRequest

*Class*

An OpenID authorization request.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class ASAuthorizationOpenIDRequest
```

## Topics

### Setting the Operation

- [`requestedOperation`](asauthorizationopenidrequest/requestedoperation.md) — The OpenID authentication operation you want this request to perform.
- [`ASAuthorization.OpenIDOperation`](asauthorization/openidoperation.md) — The kinds of operations that you can perform with OpenID authentication.

### Setting the Scope

- [`requestedScopes`](asauthorizationopenidrequest/requestedscopes.md) — The contact information to be requested from the user during authentication.
- [`ASAuthorization.Scope`](asauthorization/scope.md) — The kinds of contact information that can be requested from the user.

### Setting the State

- [`state`](asauthorizationopenidrequest/state.md) — Data that’s returned to you unmodified in the corresponding credential after a successful authentication.

### Setting the Nonce

- [`nonce`](asauthorizationopenidrequest/nonce.md) — A string value to pass to the identity provider.

## Relationships

### Inherits From

- [`ASAuthorizationRequest`](asauthorizationrequest.md) — A base class for different kinds of authorization requests.

### Inherited By

- [`ASAuthorizationAppleIDRequest`](asauthorizationappleidrequest.md) — An OpenID authorization request that relies on the user’s Apple ID.
- [`ASAuthorizationSingleSignOnRequest`](asauthorizationsinglesignonrequest.md) — An OpenID authorization request that provides single sign-on (SSO) functionality.

### Conforms To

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

### Creating Requests

- [`createRequest()`](asauthorizationappleidprovider/createrequest().md) — Creates a new Apple ID authorization request.
- [`ASAuthorizationAppleIDRequest`](asauthorizationappleidrequest.md) — An OpenID authorization request that relies on the user’s Apple ID.
