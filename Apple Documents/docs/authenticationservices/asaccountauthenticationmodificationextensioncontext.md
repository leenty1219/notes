---
title: "ASAccountAuthenticationModificationExtensionContext"
path: /documentation/authenticationservices/asaccountauthenticationmodificationextensioncontext
url: https://developer.apple.com/documentation/authenticationservices/asaccountauthenticationmodificationextensioncontext
kind: class
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# ASAccountAuthenticationModificationExtensionContext

*Class*

An object that you interact with to change an account’s password or to upgrade to Sign in with Apple.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
class ASAccountAuthenticationModificationExtensionContext
```

## Overview

> **Note**
>
>  This class ignores calls from Mac apps built with Mac Catalyst.

## Topics

### Handling Requests

- [`completeUpgradeToSignInWithApple(userInfo:)`](asaccountauthenticationmodificationextensioncontext/completeupgradetosigninwithapple(userinfo_)~6c20e2.md) — Completes the process of upgrading an account’s authentication credentials from using passwords to using Sign in with Apple.
- [`completeChangePasswordRequest(updatedCredential:userInfo:)`](asaccountauthenticationmodificationextensioncontext/completechangepasswordrequest(updatedcredential_userinfo_)~0a3b67.md) — Completes a request to update an account’s authentication credentials from using a weak password to using a strong password.
- [`getSignInWithAppleUpgradeAuthorization(state:nonce:completionHandler:)`](asaccountauthenticationmodificationextensioncontext/getsigninwithappleupgradeauthorization(state_nonce_completionhandler_)~761079.md) — Retrieves the user’s current Sign in with Apple authorization credentials.
- [`cancelRequest(withError:)`](asaccountauthenticationmodificationextensioncontext/cancelrequest(witherror_)~7a9eaf.md) — Cancels a request with an error.
- [`ASExtensionLocalizedFailureReasonErrorKey`](asextensionlocalizedfailurereasonerrorkey.md) — A key that specifies a string value to show to the user when a request fails.

## Relationships

### Inherits From

- [`NSExtensionContext`](../foundation/nsextensioncontext.md) — The host app context from which an app extension is invoked.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Automatic security upgrades

- [Upgrading Account Security With an Account Authentication Modification Extension](upgrading-account-security-with-an-account-authentication-modification-extension.md) — Automatically and transparently convert accounts to Sign in with Apple or to use strong passwords for improved security.
- [`ASAccountAuthenticationModificationController`](asaccountauthenticationmodificationcontroller.md) — An object that performs a request to modify an account’s authentication properties.
- [`ASAccountAuthenticationModificationViewController`](asaccountauthenticationmodificationviewcontroller.md) — A view controller that can upgrade user passwords to strong passwords, or convert accounts to use Sign in with Apple.
