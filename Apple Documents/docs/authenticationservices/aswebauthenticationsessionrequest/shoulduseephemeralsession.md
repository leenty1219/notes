---
title: "shouldUseEphemeralSession"
path: /documentation/authenticationservices/aswebauthenticationsessionrequest/shoulduseephemeralsession
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsessionrequest/shoulduseephemeralsession
kind: property
module: Authentication Services
platforms: "macOS 10.15+"
---

# shouldUseEphemeralSession

*Instance Property*

A Boolean that indicates whether the browser should use a private browsing session.

**Availability:** macOS 10.15+

```swift
var shouldUseEphemeralSession: Bool { get }
```

## Mentioned in

- [Supporting Single Sign-On in a Web Browser App](../supporting-single-sign-on-in-a-web-browser-app.md)

## See Also

### Interpreting a request

- [`url`](url.md) — The web address the browser should use to perform the authentication request.
- [`uuid`](uuid.md) — A unique identifier for the request.
- [`additionalHeaderFields`](additionalheaderfields.md) — Additional headers to send when loading the initial URL.
