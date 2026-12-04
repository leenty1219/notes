---
title: "accountAuthenticationModificationController(_:didFail:error:)"
path: /documentation/authenticationservices/asaccountauthenticationmodificationcontrollerdelegate/accountauthenticationmodificationcontroller(_:didfail:error:)
url: https://developer.apple.com/documentation/authenticationservices/asaccountauthenticationmodificationcontrollerdelegate/accountauthenticationmodificationcontroller(_:didfail:error:)
kind: method
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# accountAuthenticationModificationController(_:didFail:error:)

*Instance Method*

Tells the delegate an account modification request failed.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
optional func accountAuthenticationModificationController(_ controller: ASAccountAuthenticationModificationController, didFail request: ASAccountAuthenticationModificationRequest, error: any Error)
```

## Parameters

- `controller`: The account authentication modification controller that initiated the request.
- `request`: The request that failed.
- `error`: An error that indicates why the request failed.

## Mentioned in

- [Upgrading Account Security With an Account Authentication Modification Extension](../upgrading-account-security-with-an-account-authentication-modification-extension.md)

## See Also

### Handling Requests

- [`accountAuthenticationModificationController(_:didSuccessfullyComplete:userInfo:)`](accountauthenticationmodificationcontroller(__didsuccessfullycomplete_userinfo_)~8d591f.md) — Tells the delegate an account modification request completed successfully.
