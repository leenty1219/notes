---
title: "presentationContextProvider"
path: /documentation/authenticationservices/asaccountauthenticationmodificationcontroller/presentationcontextprovider
url: https://developer.apple.com/documentation/authenticationservices/asaccountauthenticationmodificationcontroller/presentationcontextprovider
kind: property
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# presentationContextProvider

*Instance Property*

An object that provides a presentation context for the account modification request’s user interface.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
weak var presentationContextProvider: (any ASAccountAuthenticationModificationControllerPresentationContextProviding)? { get set }
```

## Mentioned in

- [Upgrading Account Security With an Account Authentication Modification Extension](../upgrading-account-security-with-an-account-authentication-modification-extension.md)

## See Also

### Configuring Requests

- [`delegate`](delegate.md) — An object that receives notifications about the request’s status.
