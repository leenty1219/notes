---
title: "prefersEphemeralWebBrowserSession"
path: /documentation/authenticationservices/aswebauthenticationsession/prefersephemeralwebbrowsersession
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsession/prefersephemeralwebbrowsersession
kind: property
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.2+"
---

# prefersEphemeralWebBrowserSession

*Instance Property*

A Boolean value that indicates whether the session should ask the browser for a private authentication session.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.2+

```swift
var prefersEphemeralWebBrowserSession: Bool { get set }
```

## Mentioned in

- [Authenticating a User Through a Web Service](../authenticating-a-user-through-a-web-service.md)

## Discussion

Set [`prefersEphemeralWebBrowserSession`](prefersephemeralwebbrowsersession.md) to `true` to request that the browser doesn’t share cookies or other browsing data between the authentication session and the user’s normal browser session.

Safari always respects the request. In macOS, someone can choose a different default browser that might or might not respect the request.

The value of this property is `false` by default.

Set this property before you call [`start()`](start().md). Otherwise it has no effect.
