---
title: "accountAuthenticationModificationController(_:didSuccessfullyComplete:userInfo:)"
path: /documentation/authenticationservices/asaccountauthenticationmodificationcontrollerdelegate/accountauthenticationmodificationcontroller(_:didsuccessfullycomplete:userinfo:)
url: https://developer.apple.com/documentation/authenticationservices/asaccountauthenticationmodificationcontrollerdelegate/accountauthenticationmodificationcontroller(_:didsuccessfullycomplete:userinfo:)
kind: method
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# accountAuthenticationModificationController(_:didSuccessfullyComplete:userInfo:)

*Instance Method*

Tells the delegate an account modification request completed successfully.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
optional func accountAuthenticationModificationController(_ controller: ASAccountAuthenticationModificationController, didSuccessfullyComplete request: ASAccountAuthenticationModificationRequest, userInfo: [AnyHashable : Any]? = nil)
```

## Parameters

- `controller`: The account authentication modification controller that initiated the request.
- `request`: The request that failed.
- `userInfo`: A dictionary that contains values from the account modification extension.

## Mentioned in

- [Upgrading Account Security With an Account Authentication Modification Extension](../upgrading-account-security-with-an-account-authentication-modification-extension.md)

## See Also

### Handling Requests

- [`accountAuthenticationModificationController(_:didFail:error:)`](accountauthenticationmodificationcontroller(__didfail_error_)~d35bd1.md) — Tells the delegate an account modification request failed.
