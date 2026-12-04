---
title: "ASAccountAuthenticationModificationControllerDelegate"
path: /documentation/authenticationservices/asaccountauthenticationmodificationcontrollerdelegate
url: https://developer.apple.com/documentation/authenticationservices/asaccountauthenticationmodificationcontrollerdelegate
kind: protocol
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# ASAccountAuthenticationModificationControllerDelegate

*Protocol*

An interface you implement for receiving success and failure statuses about modification of an account’s authentication properties.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
protocol ASAccountAuthenticationModificationControllerDelegate : NSObjectProtocol
```

## Mentioned in

- [Upgrading Account Security With an Account Authentication Modification Extension](upgrading-account-security-with-an-account-authentication-modification-extension.md)

## Topics

### Handling Requests

- [`accountAuthenticationModificationController(_:didSuccessfullyComplete:userInfo:)`](asaccountauthenticationmodificationcontrollerdelegate/accountauthenticationmodificationcontroller(__didsuccessfullycomplete_userinfo_)~8d591f.md) — Tells the delegate an account modification request completed successfully.
- [`accountAuthenticationModificationController(_:didFail:error:)`](asaccountauthenticationmodificationcontrollerdelegate/accountauthenticationmodificationcontroller(__didfail_error_)~d35bd1.md) — Tells the delegate an account modification request failed.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Handling Modification Requests

- [`cancelRequest()`](asaccountauthenticationmodificationviewcontroller/cancelrequest().md) — Cancels a request that the user initiated.
- [`ASAccountAuthenticationModificationControllerPresentationContextProviding`](asaccountauthenticationmodificationcontrollerpresentationcontextproviding.md) — An interface you implement to coordinate presentation of the user interface when modifying an account’s authentication properties.
