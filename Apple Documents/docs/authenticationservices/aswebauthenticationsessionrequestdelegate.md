---
title: "ASWebAuthenticationSessionRequestDelegate"
path: /documentation/authenticationservices/aswebauthenticationsessionrequestdelegate
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsessionrequestdelegate
kind: protocol
module: Authentication Services
platforms: "macOS 10.15+"
---

# ASWebAuthenticationSessionRequestDelegate

*Protocol*

An interface through which the session request can inform its delegate, which is typically a browser, about the outcome of the authentication attempt.

**Availability:** macOS 10.15+

```swift
protocol ASWebAuthenticationSessionRequestDelegate : NSObjectProtocol
```

## Topics

### Responding to Completion Events

- [`authenticationSessionRequest(_:didCompleteWithCallbackURL:)`](aswebauthenticationsessionrequestdelegate/authenticationsessionrequest(__didcompletewithcallbackurl_)~a14096.md) — Tells the delegate, typically a browser, that the authentication completed successfully.
- [`authenticationSessionRequest(_:didCancelWithError:)`](aswebauthenticationsessionrequestdelegate/authenticationsessionrequest(__didcancelwitherror_)~ac2805.md) — Tells the delegate, typically a browser, that the authentication was canceled.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Indicating completion

- [`delegate`](aswebauthenticationsessionrequest/delegate.md) — A delegate that the session request instance informs about authentication completion.
