---
title: "ASWebAuthenticationSessionWebBrowserSessionHandling"
path: /documentation/authenticationservices/aswebauthenticationsessionwebbrowsersessionhandling
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsessionwebbrowsersessionhandling
kind: protocol
module: Authentication Services
platforms: "macOS 10.15+"
---

# ASWebAuthenticationSessionWebBrowserSessionHandling

*Protocol*

An interface that a session handler implements to handle login requests from an app.

**Availability:** macOS 10.15+

```swift
protocol ASWebAuthenticationSessionWebBrowserSessionHandling
```

## Mentioned in

- [Supporting Single Sign-On in a Web Browser App](supporting-single-sign-on-in-a-web-browser-app.md)

## Topics

### Starting and Stopping a Session Request

- [`begin(_:)`](aswebauthenticationsessionwebbrowsersessionhandling/begin(__)~388974.md) — Handles the given session request from an app.
- [`cancel(_:)`](aswebauthenticationsessionwebbrowsersessionhandling/cancel(__)~b0fffa.md) — Cancels the process of handling the given request.
- [`ASWebAuthenticationSessionRequest`](aswebauthenticationsessionrequest.md) — A login session request that a web browser receives from an app.

## See Also

### Handling a Session Request

- [`sessionHandler`](aswebauthenticationsessionwebbrowsersessionmanager/sessionhandler.md) — A handler that a web browser provides to handle session requests from an app.
