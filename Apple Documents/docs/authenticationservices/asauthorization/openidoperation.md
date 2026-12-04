---
title: "ASAuthorization.OpenIDOperation"
path: /documentation/authenticationservices/asauthorization/openidoperation
url: https://developer.apple.com/documentation/authenticationservices/asauthorization/openidoperation
kind: struct
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ASAuthorization.OpenIDOperation

*Structure*

The kinds of operations that you can perform with OpenID authentication.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct OpenIDOperation
```

## Discussion

Use one of these values as the [`requestedOperation`](../asauthorizationopenidrequest/requestedoperation.md) property in an OpenID request that you make with an instance of either [`ASAuthorizationAppleIDRequest`](../asauthorizationappleidrequest.md) or [`ASAuthorizationSingleSignOnRequest`](../asauthorizationsinglesignonrequest.md).

## Topics

### Operation Types

- [`operationLogin`](openidoperation/operationlogin.md) — An operation used to authenticate a user.
- [`operationRefresh`](openidoperation/operationrefresh.md) — An operation that refreshes the logged-in user’s credentials.
- [`operationLogout`](openidoperation/operationlogout.md) — An operation that ends an authenticated session.
- [`operationImplicit`](openidoperation/operationimplicit.md) — An operation that depends on the particular kind of credential provider.

### Creating an Operation

- [`init(_:)`](openidoperation/init(__)~00a2b9.md) — Creates an operation from the given string.
- [`init(rawValue:)`](openidoperation/init(rawvalue_)~856649.md) — Creates an operation from the given string.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Setting the Operation

- [`requestedOperation`](../asauthorizationopenidrequest/requestedoperation.md) — The OpenID authentication operation you want this request to perform.
