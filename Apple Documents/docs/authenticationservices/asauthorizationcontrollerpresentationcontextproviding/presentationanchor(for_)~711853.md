---
title: "presentationAnchor(for:)"
path: /documentation/authenticationservices/asauthorizationcontrollerpresentationcontextproviding/presentationanchor(for:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationcontrollerpresentationcontextproviding/presentationanchor(for:)
kind: method
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# presentationAnchor(for:)

*Instance Method*

Tells the delegate from which window it should present content to the user.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
func presentationAnchor(for controller: ASAuthorizationController) -> ASPresentationAnchor
```

## Parameters

- `controller`: The controller asking for the presentation anchor.

## Return Value

A user interface element that can act as the anchor for the authorization presentation.

## See Also

### Specifying the Anchor

- [`ASPresentationAnchor`](../aspresentationanchor.md) — A platform-specific type that indicates the kind of user interface element to use as a presentation anchor.
