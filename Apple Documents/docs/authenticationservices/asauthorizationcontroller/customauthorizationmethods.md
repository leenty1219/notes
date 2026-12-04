---
title: "customAuthorizationMethods"
path: /documentation/authenticationservices/asauthorizationcontroller/customauthorizationmethods
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationcontroller/customauthorizationmethods
kind: property
module: Authentication Services
platforms: "tvOS 15.0+"
---

# customAuthorizationMethods

*Instance Property*

An array of custom authorization methods for the user to choose.

**Availability:** tvOS 15.0+

```swift
var customAuthorizationMethods: [ASAuthorizationCustomMethod] { get set }
```

## Discussion

Custom authorization methods provide a unified interface for signing in to apps, while allowing the developer to customize the login experience. For example, use [`other`](../asauthorizationcustommethod/other.md) to display a username and password field, a web-based flow, or a custom user interface.

## See Also

### Apple TV authentication

- [`authorizationController(_:didCompleteWithCustomMethod:)`](../asauthorizationcontrollerdelegate/authorizationcontroller(__didcompletewithcustommethod_)~be5e8d.md) — Informs the delegate when authorization completes, and specifies the custom method the user selected.
- [`ASAuthorizationCustomMethod`](../asauthorizationcustommethod.md) — The custom authorization method.
