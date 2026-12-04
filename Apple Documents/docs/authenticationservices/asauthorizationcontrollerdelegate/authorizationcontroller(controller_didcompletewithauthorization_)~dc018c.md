---
title: "authorizationController(controller:didCompleteWithAuthorization:)"
path: /documentation/authenticationservices/asauthorizationcontrollerdelegate/authorizationcontroller(controller:didcompletewithauthorization:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationcontrollerdelegate/authorizationcontroller(controller:didcompletewithauthorization:)
kind: method
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# authorizationController(controller:didCompleteWithAuthorization:)

*Instance Method*

Tells the delegate when authorization completes successfully.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
optional func authorizationController(controller: ASAuthorizationController, didCompleteWithAuthorization authorization: ASAuthorization)
```

## Parameters

- `controller`: The controller that performs the authorization request.
- `authorization`: An encapsulation of the successful authorization.

## Mentioned in

- [Supporting passkeys](../supporting-passkeys.md)
- [Supporting Security Key Authentication Using Physical Keys](../supporting-security-key-authentication-using-physical-keys.md)

## See Also

### Handling Successful Authorization

- [`authorizationController(_:didCompleteWithCustomMethod:)`](authorizationcontroller(__didcompletewithcustommethod_)~be5e8d.md) — Informs the delegate when authorization completes, and specifies the custom method the user selected.
- [`ASAuthorization`](../asauthorization.md) — The encapsulation of a successful authorization by a controller.
