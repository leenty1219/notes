---
title: "presentationContextProvider"
path: /documentation/authenticationservices/aswebauthenticationsession/presentationcontextprovider
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsession/presentationcontextprovider
kind: property
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+"
---

# presentationContextProvider

*Instance Property*

A delegate that provides a display context in which the system can present an authentication session to the user.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+

```swift
weak var presentationContextProvider: (any ASWebAuthenticationPresentationContextProviding)? { get set }
```

## Mentioned in

- [Authenticating a User Through a Web Service](../authenticating-a-user-through-a-web-service.md)

## See Also

### Presenting a Session

- [`ASWebAuthenticationPresentationContextProviding`](../aswebauthenticationpresentationcontextproviding.md) — An interface the session uses to ask a delegate for a presentation context.
