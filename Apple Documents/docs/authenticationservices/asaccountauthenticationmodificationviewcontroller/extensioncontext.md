---
title: "extensionContext"
path: /documentation/authenticationservices/asaccountauthenticationmodificationviewcontroller/extensioncontext
url: https://developer.apple.com/documentation/authenticationservices/asaccountauthenticationmodificationviewcontroller/extensioncontext
kind: property
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# extensionContext

*Instance Property*

The context your account authentication modification extension uses to provide information to the system.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
var extensionContext: ASAccountAuthenticationModificationExtensionContext { get }
```

## Mentioned in

- [Upgrading Account Security With an Account Authentication Modification Extension](../upgrading-account-security-with-an-account-authentication-modification-extension.md)

## Discussion

Your extension uses the extension context to communicate with the system during the upgrade process.
