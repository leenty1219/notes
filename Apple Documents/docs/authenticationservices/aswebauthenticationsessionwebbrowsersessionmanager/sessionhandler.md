---
title: "sessionHandler"
path: /documentation/authenticationservices/aswebauthenticationsessionwebbrowsersessionmanager/sessionhandler
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsessionwebbrowsersessionmanager/sessionhandler
kind: property
module: Authentication Services
platforms: "macOS 10.15+"
---

# sessionHandler

*Instance Property*

A handler that a web browser provides to handle session requests from an app.

**Availability:** macOS 10.15+

```swift
var sessionHandler: any ASWebAuthenticationSessionWebBrowserSessionHandling { get set }
```

## Mentioned in

- [Supporting Single Sign-On in a Web Browser App](../supporting-single-sign-on-in-a-web-browser-app.md)

## Discussion

To enable a web browser that you write to participate in single sign-on (SSO), adopt the [`ASWebAuthenticationSessionWebBrowserSessionHandling`](../aswebauthenticationsessionwebbrowsersessionhandling.md) protocol, and then set your browser app as the [`shared`](shared.md) manager’s [`sessionHandler`](sessionhandler.md).

## See Also

### Handling a Session Request

- [`ASWebAuthenticationSessionWebBrowserSessionHandling`](../aswebauthenticationsessionwebbrowsersessionhandling.md) — An interface that a session handler implements to handle login requests from an app.
