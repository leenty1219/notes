---
title: "shared"
path: /documentation/authenticationservices/aswebauthenticationsessionwebbrowsersessionmanager/shared
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsessionwebbrowsersessionmanager/shared
kind: property
module: Authentication Services
platforms: "macOS 10.15+"
---

# shared

*Type Property*

The shared manager for which a web browser acts as the session handler.

**Availability:** macOS 10.15+

```swift
class var shared: ASWebAuthenticationSessionWebBrowserSessionManager { get }
```

## Discussion

Use this singleton when supporting single sign-on (SSO) in a web browser app. Make the web browser adopt the [`ASWebAuthenticationSessionWebBrowserSessionHandling`](../aswebauthenticationsessionwebbrowsersessionhandling.md) protocol, and set it as the shared manager’s [`sessionHandler`](sessionhandler.md). This allows your browser app to receive and process [`ASWebAuthenticationSessionRequest`](../aswebauthenticationsessionrequest.md) instances from other apps.
