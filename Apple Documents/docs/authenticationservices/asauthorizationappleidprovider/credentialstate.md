---
title: "ASAuthorizationAppleIDProvider.CredentialState"
path: /documentation/authenticationservices/asauthorizationappleidprovider/credentialstate
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationappleidprovider/credentialstate
kind: enum
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ASAuthorizationAppleIDProvider.CredentialState

*Enumeration*

Possible values for the credential state of a user.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum CredentialState
```

## Topics

### User Credential States

- [`ASAuthorizationAppleIDProvider.CredentialState.authorized`](credentialstate/authorized.md) — The user is authorized.
- [`ASAuthorizationAppleIDProvider.CredentialState.notFound`](credentialstate/notfound.md) — The user hasn’t established a relationship with Sign in with Apple.
- [`ASAuthorizationAppleIDProvider.CredentialState.revoked`](credentialstate/revoked.md) — The given user’s authorization has been revoked and they should be signed out.
- [`ASAuthorizationAppleIDProvider.CredentialState.transferred`](credentialstate/transferred.md) — The app has been transferred to a different team, and you need to migrate the user’s identifier.

### Initializers

- [`init(rawValue:)`](credentialstate/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting State

- [`getCredentialState(forUserID:completion:)`](getcredentialstate(foruserid_completion_)~e566dd.md) — Returns the credential state for the given user in a completion handler.
- [`credentialRevokedNotification`](credentialrevokednotification.md) — A notification that indicates the user’s credentials have been revoked and they should be signed out.
