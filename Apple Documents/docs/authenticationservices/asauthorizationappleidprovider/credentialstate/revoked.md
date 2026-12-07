---
title: "ASAuthorizationAppleIDProvider.CredentialState.revoked"
path: /documentation/authenticationservices/asauthorizationappleidprovider/credentialstate/revoked
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationappleidprovider/credentialstate/revoked
kind: case
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ASAuthorizationAppleIDProvider.CredentialState.revoked

*Case*

The given user’s authorization has been revoked and they should be signed out.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
case revoked
```

## See Also

### User Credential States

- [`ASAuthorizationAppleIDProvider.CredentialState.authorized`](authorized.md) — The user is authorized.
- [`ASAuthorizationAppleIDProvider.CredentialState.notFound`](notfound.md) — The user hasn’t established a relationship with Sign in with Apple.
- [`ASAuthorizationAppleIDProvider.CredentialState.transferred`](transferred.md) — The app has been transferred to a different team, and you need to migrate the user’s identifier.
