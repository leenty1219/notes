---
title: "uuid"
path: /documentation/authenticationservices/aswebauthenticationsessionrequest/uuid
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsessionrequest/uuid
kind: property
module: Authentication Services
platforms: "macOS 10.15+"
---

# uuid

*Instance Property*

A unique identifier for the request.

**Availability:** macOS 10.15+

```swift
var uuid: UUID { get }
```

## Mentioned in

- [Supporting Single Sign-On in a Web Browser App](../supporting-single-sign-on-in-a-web-browser-app.md)

## See Also

### Interpreting a request

- [`url`](url.md) — The web address the browser should use to perform the authentication request.
- [`shouldUseEphemeralSession`](shoulduseephemeralsession.md) — A Boolean that indicates whether the browser should use a private browsing session.
- [`additionalHeaderFields`](additionalheaderfields.md) — Additional headers to send when loading the initial URL.
