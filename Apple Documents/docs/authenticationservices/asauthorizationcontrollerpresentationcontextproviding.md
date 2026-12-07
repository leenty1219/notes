---
title: "ASAuthorizationControllerPresentationContextProviding"
path: /documentation/authenticationservices/asauthorizationcontrollerpresentationcontextproviding
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationcontrollerpresentationcontextproviding
kind: protocol
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# ASAuthorizationControllerPresentationContextProviding

*Protocol*

An interface the controller uses to ask a delegate for a presentation context.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
@MainActor protocol ASAuthorizationControllerPresentationContextProviding : NSObjectProtocol
```

## Mentioned in

- [Authenticating people by using passkeys in browser apps](authenticating-people-by-using-passkeys-in-browser-apps.md)

## Topics

### Specifying the Anchor

- [`presentationAnchor(for:)`](asauthorizationcontrollerpresentationcontextproviding/presentationanchor(for_)~711853.md) — Tells the delegate from which window it should present content to the user.
- [`ASPresentationAnchor`](aspresentationanchor.md) — A platform-specific type that indicates the kind of user interface element to use as a presentation anchor.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Presenting requests

- [`presentationContextProvider`](asauthorizationcontroller/presentationcontextprovider.md) — A delegate that provides a display context in which the system can present an authorization interface to the user.
