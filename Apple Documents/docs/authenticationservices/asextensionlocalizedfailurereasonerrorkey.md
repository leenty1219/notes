---
title: "ASExtensionLocalizedFailureReasonErrorKey"
path: /documentation/authenticationservices/asextensionlocalizedfailurereasonerrorkey
url: https://developer.apple.com/documentation/authenticationservices/asextensionlocalizedfailurereasonerrorkey
kind: var
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# ASExtensionLocalizedFailureReasonErrorKey

*Global Variable*

A key that specifies a string value to show to the user when a request fails.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
let ASExtensionLocalizedFailureReasonErrorKey: String
```

## Discussion

When canceling a request, your extension calls [`cancelRequest(withError:)`](asaccountauthenticationmodificationextensioncontext/cancelrequest(witherror_)~7a9eaf.md). The system informs the user that the request failed. To show additional information regarding the failure, use this key to set a string value in the error’s `userInfo` dictionary.

## See Also

### Handling Requests

- [`completeUpgradeToSignInWithApple(userInfo:)`](asaccountauthenticationmodificationextensioncontext/completeupgradetosigninwithapple(userinfo_)~6c20e2.md) — Completes the process of upgrading an account’s authentication credentials from using passwords to using Sign in with Apple.
- [`completeChangePasswordRequest(updatedCredential:userInfo:)`](asaccountauthenticationmodificationextensioncontext/completechangepasswordrequest(updatedcredential_userinfo_)~0a3b67.md) — Completes a request to update an account’s authentication credentials from using a weak password to using a strong password.
- [`getSignInWithAppleUpgradeAuthorization(state:nonce:completionHandler:)`](asaccountauthenticationmodificationextensioncontext/getsigninwithappleupgradeauthorization(state_nonce_completionhandler_)~761079.md) — Retrieves the user’s current Sign in with Apple authorization credentials.
- [`cancelRequest(withError:)`](asaccountauthenticationmodificationextensioncontext/cancelrequest(witherror_)~7a9eaf.md) — Cancels a request with an error.
