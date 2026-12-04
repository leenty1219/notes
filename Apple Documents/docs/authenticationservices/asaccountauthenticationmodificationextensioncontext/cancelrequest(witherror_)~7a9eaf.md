---
title: "cancelRequest(withError:)"
path: /documentation/authenticationservices/asaccountauthenticationmodificationextensioncontext/cancelrequest(witherror:)
url: https://developer.apple.com/documentation/authenticationservices/asaccountauthenticationmodificationextensioncontext/cancelrequest(witherror:)
kind: method
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# cancelRequest(withError:)

*Instance Method*

Cancels a request with an error.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
func cancelRequest(withError error: any Error)
```

## Parameters

- `error`: An error that indicates the reason for the canceled request.

## Mentioned in

- [Upgrading Account Security With an Account Authentication Modification Extension](../upgrading-account-security-with-an-account-authentication-modification-extension.md)

## Discussion

If the user cancels the request, use the [`ASExtensionError.Code.userCanceled`](../asextensionerror/code/usercanceled.md) error code in the `error`. If the request requires user interaction, use [`ASExtensionError.Code.userInteractionRequired`](../asextensionerror/code/userinteractionrequired.md) instead.

To include additional information regarding the failure, use [`ASExtensionLocalizedFailureReasonErrorKey`](../asextensionlocalizedfailurereasonerrorkey.md) to set a string value in the error’s `userInfo` dictionary. The system displays this string value to the user.

## See Also

### Handling Requests

- [`completeUpgradeToSignInWithApple(userInfo:)`](completeupgradetosigninwithapple(userinfo_)~6c20e2.md) — Completes the process of upgrading an account’s authentication credentials from using passwords to using Sign in with Apple.
- [`completeChangePasswordRequest(updatedCredential:userInfo:)`](completechangepasswordrequest(updatedcredential_userinfo_)~0a3b67.md) — Completes a request to update an account’s authentication credentials from using a weak password to using a strong password.
- [`getSignInWithAppleUpgradeAuthorization(state:nonce:completionHandler:)`](getsigninwithappleupgradeauthorization(state_nonce_completionhandler_)~761079.md) — Retrieves the user’s current Sign in with Apple authorization credentials.
- [`ASExtensionLocalizedFailureReasonErrorKey`](../asextensionlocalizedfailurereasonerrorkey.md) — A key that specifies a string value to show to the user when a request fails.
