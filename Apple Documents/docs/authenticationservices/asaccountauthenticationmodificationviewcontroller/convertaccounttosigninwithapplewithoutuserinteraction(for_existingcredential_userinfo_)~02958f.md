---
title: "convertAccountToSignInWithAppleWithoutUserInteraction(for:existingCredential:userInfo:)"
path: /documentation/authenticationservices/asaccountauthenticationmodificationviewcontroller/convertaccounttosigninwithapplewithoutuserinteraction(for:existingcredential:userinfo:)
url: https://developer.apple.com/documentation/authenticationservices/asaccountauthenticationmodificationviewcontroller/convertaccounttosigninwithapplewithoutuserinteraction(for:existingcredential:userinfo:)
kind: method
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# convertAccountToSignInWithAppleWithoutUserInteraction(for:existingCredential:userInfo:)

*Instance Method*

Converts an account’s authentication mechanism from using passwords to using Sign in with Apple.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
func convertAccountToSignInWithAppleWithoutUserInteraction(for serviceIdentifier: ASCredentialServiceIdentifier, existingCredential: ASPasswordCredential, userInfo: [AnyHashable : Any]? = nil)
```

## Parameters

- `serviceIdentifier`: An identifier that represents a particular service that the user needs a credential for, like a web site.
- `existingCredential`: The current password credential for the service.
- `userInfo`: A dictionary that contains app-specific values when the request to upgrade to Sign in with Apple initiates from the parent app. If the request to upgrade to Sign in with Apple doesn’t initiate from the app, this parameter is `nil`.

## Mentioned in

- [Upgrading Account Security With an Account Authentication Modification Extension](../upgrading-account-security-with-an-account-authentication-modification-extension.md)

## See Also

### Upgrading to Sign in with Apple

- [`prepareInterfaceToConvertAccountToSignInWithApple(for:existingCredential:userInfo:)`](prepareinterfacetoconvertaccounttosigninwithapple(for_existingcredential_userinfo_)~31da9d.md) — Prepares the view controller’s interface that displays when converting an account that uses password authentication to use Sign in with Apple.
- [`ASAccountAuthenticationModificationSupportsUpgradeToSignInWithApple`](../../bundleresources/information-property-list/nsextension/asaccountauthenticationmodificationsupportsupgradetosigninwithapple.md) — A Boolean value that indicates whether the extension supports upgrading from using password authentication to using Sign in with Apple.
