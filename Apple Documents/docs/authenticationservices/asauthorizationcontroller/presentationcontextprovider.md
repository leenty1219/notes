---
title: "presentationContextProvider"
path: /documentation/authenticationservices/asauthorizationcontroller/presentationcontextprovider
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationcontroller/presentationcontextprovider
kind: property
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# presentationContextProvider

*Instance Property*

A delegate that provides a display context in which the system can present an authorization interface to the user.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
weak var presentationContextProvider: (any ASAuthorizationControllerPresentationContextProviding)? { get set }
```

## See Also

### Presenting requests

- [`ASAuthorizationControllerPresentationContextProviding`](../asauthorizationcontrollerpresentationcontextproviding.md) — An interface the controller uses to ask a delegate for a presentation context.
