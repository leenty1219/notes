---
title: "completeChangePasswordRequest(updatedCredential:userInfo:)"
path: /documentation/authenticationservices/asaccountauthenticationmodificationextensioncontext/completechangepasswordrequest(updatedcredential:userinfo:)
url: https://developer.apple.com/documentation/authenticationservices/asaccountauthenticationmodificationextensioncontext/completechangepasswordrequest(updatedcredential:userinfo:)
kind: method
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# completeChangePasswordRequest(updatedCredential:userInfo:)

*Instance Method*

Completes a request to update an account’s authentication credentials from using a weak password to using a strong password.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
func completeChangePasswordRequest(updatedCredential: ASPasswordCredential, userInfo: [AnyHashable : Any]? = nil)
```

## Parameters

- `updatedCredential`: The new credentials to store in the user’s keychain.
- `userInfo`: A dictionary that contains details to pass to the extension’s containing app if the app initiated the account modification request.

## Mentioned in

- [Upgrading Account Security With an Account Authentication Modification Extension](../upgrading-account-security-with-an-account-authentication-modification-extension.md)

## Discussion

To receive the `userInfo` dictionary in your app, set a delegate on the [`ASAccountAuthenticationModificationController`](../asaccountauthenticationmodificationcontroller.md) when initiating the request. The delegate receives the `userInfo` dictionary as a parameter to [`accountAuthenticationModificationController(_:didSuccessfullyComplete:userInfo:)`](../asaccountauthenticationmodificationcontrollerdelegate/accountauthenticationmodificationcontroller(__didsuccessfullycomplete_userinfo_)~8d591f.md).

## See Also

### Handling Requests

- [`completeUpgradeToSignInWithApple(userInfo:)`](completeupgradetosigninwithapple(userinfo_)~6c20e2.md) — Completes the process of upgrading an account’s authentication credentials from using passwords to using Sign in with Apple.
- [`getSignInWithAppleUpgradeAuthorization(state:nonce:completionHandler:)`](getsigninwithappleupgradeauthorization(state_nonce_completionhandler_)~761079.md) — Retrieves the user’s current Sign in with Apple authorization credentials.
- [`cancelRequest(withError:)`](cancelrequest(witherror_)~7a9eaf.md) — Cancels a request with an error.
- [`ASExtensionLocalizedFailureReasonErrorKey`](../asextensionlocalizedfailurereasonerrorkey.md) — A key that specifies a string value to show to the user when a request fails.
