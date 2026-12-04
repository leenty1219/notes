---
title: "authorizationStateForPlatformCredentials"
path: /documentation/authenticationservices/asauthorizationwebbrowserpublickeycredentialmanager/authorizationstateforplatformcredentials
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowserpublickeycredentialmanager/authorizationstateforplatformcredentials
kind: property
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.4+, macOS 13.3+"
---

# authorizationStateForPlatformCredentials

*Instance Property*

Returns a value that indicates whether the browser app has access to a person’s passkeys.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.4+, macOS 13.3+

```swift
var authorizationStateForPlatformCredentials: ASAuthorizationWebBrowserPublicKeyCredentialManager.AuthorizationState { get }
```

## Mentioned in

- [Authenticating people by using passkeys in browser apps](../authenticating-people-by-using-passkeys-in-browser-apps.md)

## See Also

### Requesting access to passkeys

- [`requestAuthorizationForPublicKeyCredentials(_:)`](requestauthorizationforpublickeycredentials(__)~a357e3.md) — Requests a person’s permission to use their passkeys.
- [`ASAuthorizationWebBrowserPublicKeyCredentialManager.AuthorizationState`](authorizationstate.md) — An enumeration of values that indicate whether the browser app has access to a person’s passkeys.
