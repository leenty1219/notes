---
title: "delegate"
path: /documentation/authenticationservices/asauthorizationcontroller/delegate
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationcontroller/delegate
kind: property
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# delegate

*Instance Property*

A delegate that the authorization controller informs about the success or failure of an authorization attempt.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
weak var delegate: (any ASAuthorizationControllerDelegate)? { get set }
```

## See Also

### Responding to request completion

- [`authorizationController(_:didCompleteWithCustomMethod:)`](../asauthorizationcontrollerdelegate/authorizationcontroller(__didcompletewithcustommethod_)~be5e8d.md) — Informs the delegate when authorization completes, and specifies the custom method the user selected.
- [`ASAuthorizationControllerDelegate`](../asauthorizationcontrollerdelegate.md) — An interface for providing information about the outcome of an authorization request.
