---
title: "ASWebAuthenticationPresentationContextProviding"
path: /documentation/authenticationservices/aswebauthenticationpresentationcontextproviding
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationpresentationcontextproviding
kind: protocol
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+"
---

# ASWebAuthenticationPresentationContextProviding

*Protocol*

An interface the session uses to ask a delegate for a presentation context.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+

```swift
@MainActor protocol ASWebAuthenticationPresentationContextProviding : NSObjectProtocol
```

## Mentioned in

- [Authenticating a User Through a Web Service](authenticating-a-user-through-a-web-service.md)

## Topics

### Specifying the Anchor

- [`presentationAnchor(for:)`](aswebauthenticationpresentationcontextproviding/presentationanchor(for_)~711853.md) — Tells the delegate from which window it should present content to the user.
- [`ASPresentationAnchor`](aspresentationanchor.md) — A platform-specific type that indicates the kind of user interface element to use as a presentation anchor.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Presenting a Session

- [`presentationContextProvider`](aswebauthenticationsession/presentationcontextprovider.md) — A delegate that provides a display context in which the system can present an authentication session to the user.
