---
title: "ASAuthorizationControllerDelegate"
path: /documentation/authenticationservices/asauthorizationcontrollerdelegate
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationcontrollerdelegate
kind: protocol
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ASAuthorizationControllerDelegate

*Protocol*

An interface for providing information about the outcome of an authorization request.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@MainActor protocol ASAuthorizationControllerDelegate : NSObjectProtocol
```

## Mentioned in

- [Supporting passkeys](supporting-passkeys.md)
- [Supporting Security Key Authentication Using Physical Keys](supporting-security-key-authentication-using-physical-keys.md)
- [Authenticating people by using passkeys in browser apps](authenticating-people-by-using-passkeys-in-browser-apps.md)

## Topics

### Handling Successful Authorization

- [`authorizationController(_:didCompleteWithCustomMethod:)`](asauthorizationcontrollerdelegate/authorizationcontroller(__didcompletewithcustommethod_)~be5e8d.md) — Informs the delegate when authorization completes, and specifies the custom method the user selected.
- [`authorizationController(controller:didCompleteWithAuthorization:)`](asauthorizationcontrollerdelegate/authorizationcontroller(controller_didcompletewithauthorization_)~dc018c.md) — Tells the delegate when authorization completes successfully.
- [`ASAuthorization`](asauthorization.md) — The encapsulation of a successful authorization by a controller.

### Handling Authorization Errors

- [`authorizationController(controller:didCompleteWithError:)`](asauthorizationcontrollerdelegate/authorizationcontroller(controller_didcompletewitherror_)~dd6acb.md) — Tells the delegate when authorization fails, and provides an error explaining why.
- [`ASAuthorizationErrorDomain`](asauthorizationerrordomain.md) — The domain of authorization errors.
- [`ASAuthorizationError`](asauthorizationerror-swift.struct.md) — Errors that can occur during authorization.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Responding to request completion

- [`delegate`](asauthorizationcontroller/delegate.md) — A delegate that the authorization controller informs about the success or failure of an authorization attempt.
- [`authorizationController(_:didCompleteWithCustomMethod:)`](asauthorizationcontrollerdelegate/authorizationcontroller(__didcompletewithcustommethod_)~be5e8d.md) — Informs the delegate when authorization completes, and specifies the custom method the user selected.
