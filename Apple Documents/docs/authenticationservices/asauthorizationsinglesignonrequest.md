---
title: "ASAuthorizationSingleSignOnRequest"
path: /documentation/authenticationservices/asauthorizationsinglesignonrequest
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationsinglesignonrequest
kind: class
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+"
---

# ASAuthorizationSingleSignOnRequest

*Class*

An OpenID authorization request that provides single sign-on (SSO) functionality.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+

```swift
class ASAuthorizationSingleSignOnRequest
```

## Topics

### Setting Options

- [`isUserInterfaceEnabled`](asauthorizationsinglesignonrequest/isuserinterfaceenabled.md)
- [`authorizationOptions`](asauthorizationsinglesignonrequest/authorizationoptions.md) — Options that control the authorization process.

## Relationships

### Inherits From

- [`ASAuthorizationOpenIDRequest`](asauthorizationopenidrequest.md) — An OpenID authorization request.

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

### Creating Authorization Requests

- [`canPerformAuthorization`](asauthorizationsinglesignonprovider/canperformauthorization.md) — A Boolean value that indicates if the provider is capable of performing authorization within a given configuration.
- [`createRequest()`](asauthorizationsinglesignonprovider/createrequest().md) — Creates a single sign-on (SSO) authorization request.
- [`ASAuthorizationOpenIDRequest`](asauthorizationopenidrequest.md) — An OpenID authorization request.
