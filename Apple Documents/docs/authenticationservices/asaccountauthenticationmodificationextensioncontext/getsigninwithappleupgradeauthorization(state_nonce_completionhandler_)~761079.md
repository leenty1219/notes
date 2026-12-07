---
title: "getSignInWithAppleUpgradeAuthorization(state:nonce:completionHandler:)"
path: /documentation/authenticationservices/asaccountauthenticationmodificationextensioncontext/getsigninwithappleupgradeauthorization(state:nonce:completionhandler:)
url: https://developer.apple.com/documentation/authenticationservices/asaccountauthenticationmodificationextensioncontext/getsigninwithappleupgradeauthorization(state:nonce:completionhandler:)
kind: method
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# getSignInWithAppleUpgradeAuthorization(state:nonce:completionHandler:)

*Instance Method*

Retrieves the user’s current Sign in with Apple authorization credentials.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
func getSignInWithAppleUpgradeAuthorization(state: String?, nonce: String?, completionHandler: @escaping @Sendable (ASAuthorizationAppleIDCredential?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

```swift
func requestSignInWithAppleUpgradeAuthorization(state: String?, nonce: String?) async throws -> ASAuthorizationAppleIDCredential
```
*Platforms: iOS, iPadOS, Mac Catalyst, visionOS*

## Parameters

- `state`: A string that contains a random value for verifying the Sign in with Apple credentials.
- `nonce`: A string that contains a random value for verifying the Sign in with Apple credentials.
- `completionHandler`: A closure that takes a parameter for the user’s current Sign in with Apple credentials, and an error if one occurs while retrieving them.

## Mentioned in

- [Upgrading Account Security With an Account Authentication Modification Extension](../upgrading-account-security-with-an-account-authentication-modification-extension.md)

## Discussion

Calling this method causes the system to present the Sign in with Apple upgrade interface, dismissing any currently presented interface.

For more information about the `state` and `nonce` parameters, see [Authenticating users with Sign in with Apple](../../signinwithapple/authenticating-users-with-sign-in-with-apple.md) and [Get the most out of Sign in with Apple](https://developer.apple.com/videos/play/wwdc2020/10173/).

## See Also

### Handling Requests

- [`completeUpgradeToSignInWithApple(userInfo:)`](completeupgradetosigninwithapple(userinfo_)~6c20e2.md) — Completes the process of upgrading an account’s authentication credentials from using passwords to using Sign in with Apple.
- [`completeChangePasswordRequest(updatedCredential:userInfo:)`](completechangepasswordrequest(updatedcredential_userinfo_)~0a3b67.md) — Completes a request to update an account’s authentication credentials from using a weak password to using a strong password.
- [`cancelRequest(withError:)`](cancelrequest(witherror_)~7a9eaf.md) — Cancels a request with an error.
- [`ASExtensionLocalizedFailureReasonErrorKey`](../asextensionlocalizedfailurereasonerrorkey.md) — A key that specifies a string value to show to the user when a request fails.
