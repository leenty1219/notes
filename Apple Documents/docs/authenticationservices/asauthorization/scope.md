---
title: "ASAuthorization.Scope"
path: /documentation/authenticationservices/asauthorization/scope
url: https://developer.apple.com/documentation/authenticationservices/asauthorization/scope
kind: struct
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ASAuthorization.Scope

*Structure*

The kinds of contact information that can be requested from the user.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Scope
```

## Discussion

Use one or more of these values in the [`requestedScopes`](../asauthorizationopenidrequest/requestedscopes.md) array that you configure in an instance of either [`ASAuthorizationAppleIDRequest`](../asauthorizationappleidrequest.md) or [`ASAuthorizationSingleSignOnRequest`](../asauthorizationsinglesignonrequest.md) to request certain contact information from the user.

Inspect the [`authorizedScopes`](../asauthorizationappleidcredential/authorizedscopes.md) array of an [`ASAuthorizationAppleIDCredential`](../asauthorizationappleidcredential.md) instance, or the (similarly named) [`authorizedScopes`](../asauthorizationsinglesignoncredential/authorizedscopes.md) array of an [`ASAuthorizationSingleSignOnCredential`](../asauthorizationsinglesignoncredential.md) instance, to see what scopes the user actually authorized. This might differ from the scopes you requested.

## Topics

### Scopes

- [`email`](scope/email.md) — A scope that includes the user’s email address.
- [`fullName`](scope/fullname.md) — A scope that includes the user’s full name.

### Creating a Scope

- [`init(_:)`](scope/init(__)~00a2b9.md) — Creates a scope from the given string.
- [`init(rawValue:)`](scope/init(rawvalue_)~856649.md) — Creates a scope from the given string.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Setting the Scope

- [`requestedScopes`](../asauthorizationopenidrequest/requestedscopes.md) — The contact information to be requested from the user during authentication.
