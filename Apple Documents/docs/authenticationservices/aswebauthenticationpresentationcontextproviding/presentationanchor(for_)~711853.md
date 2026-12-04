---
title: "presentationAnchor(for:)"
path: /documentation/authenticationservices/aswebauthenticationpresentationcontextproviding/presentationanchor(for:)
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationpresentationcontextproviding/presentationanchor(for:)
kind: method
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+"
---

# presentationAnchor(for:)

*Instance Method*

Tells the delegate from which window it should present content to the user.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+

```swift
func presentationAnchor(for session: ASWebAuthenticationSession) -> ASPresentationAnchor
```

## Parameters

- `session`: The session asking for the presentation anchor.

## Return Value

A user interface element that can act as the anchor for the authentication presentation.

## Mentioned in

- [Authenticating a User Through a Web Service](../authenticating-a-user-through-a-web-service.md)

## See Also

### Specifying the Anchor

- [`ASPresentationAnchor`](../aspresentationanchor.md) — A platform-specific type that indicates the kind of user interface element to use as a presentation anchor.
