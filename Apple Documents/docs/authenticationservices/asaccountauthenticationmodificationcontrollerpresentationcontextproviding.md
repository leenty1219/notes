---
title: "ASAccountAuthenticationModificationControllerPresentationContextProviding"
path: /documentation/authenticationservices/asaccountauthenticationmodificationcontrollerpresentationcontextproviding
url: https://developer.apple.com/documentation/authenticationservices/asaccountauthenticationmodificationcontrollerpresentationcontextproviding
kind: protocol
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+"
---

# ASAccountAuthenticationModificationControllerPresentationContextProviding

*Protocol*

An interface you implement to coordinate presentation of the user interface when modifying an account’s authentication properties.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, visionOS 1.0+

```swift
@MainActor protocol ASAccountAuthenticationModificationControllerPresentationContextProviding : NSObjectProtocol
```

## Mentioned in

- [Upgrading Account Security With an Account Authentication Modification Extension](upgrading-account-security-with-an-account-authentication-modification-extension.md)

## Topics

### Presenting the Account Modification Interface

- [`presentationAnchor(for:)`](asaccountauthenticationmodificationcontrollerpresentationcontextproviding/presentationanchor(for_)~711853.md) — Returns the most appropriate window for presenting the authentication modification interface.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Handling Modification Requests

- [`cancelRequest()`](asaccountauthenticationmodificationviewcontroller/cancelrequest().md) — Cancels a request that the user initiated.
- [`ASAccountAuthenticationModificationControllerDelegate`](asaccountauthenticationmodificationcontrollerdelegate.md) — An interface you implement for receiving success and failure statuses about modification of an account’s authentication properties.
