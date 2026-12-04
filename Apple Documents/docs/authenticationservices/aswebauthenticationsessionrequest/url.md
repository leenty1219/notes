---
title: "url"
path: /documentation/authenticationservices/aswebauthenticationsessionrequest/url
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsessionrequest/url
kind: property
module: Authentication Services
platforms: "macOS 10.15+"
---

# url

*Instance Property*

The web address the browser should use to perform the authentication request.

**Availability:** macOS 10.15+

```swift
var url: URL { get }
```

## Mentioned in

- [Supporting Single Sign-On in a Web Browser App](../supporting-single-sign-on-in-a-web-browser-app.md)

## See Also

### Interpreting a request

- [`shouldUseEphemeralSession`](shoulduseephemeralsession.md) — A Boolean that indicates whether the browser should use a private browsing session.
- [`uuid`](uuid.md) — A unique identifier for the request.
- [`additionalHeaderFields`](additionalheaderfields.md) — Additional headers to send when loading the initial URL.
