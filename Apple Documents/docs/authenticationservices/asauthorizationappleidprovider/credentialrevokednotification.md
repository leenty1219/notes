---
title: "credentialRevokedNotification"
path: /documentation/authenticationservices/asauthorizationappleidprovider/credentialrevokednotification
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationappleidprovider/credentialrevokednotification
kind: property
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# credentialRevokedNotification

*Type Property*

A notification that indicates the user’s credentials have been revoked and they should be signed out.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class let credentialRevokedNotification: NSNotification.Name
```

## See Also

### Getting State

- [`getCredentialState(forUserID:completion:)`](getcredentialstate(foruserid_completion_)~e566dd.md) — Returns the credential state for the given user in a completion handler.
- [`ASAuthorizationAppleIDProvider.CredentialState`](credentialstate.md) — Possible values for the credential state of a user.
