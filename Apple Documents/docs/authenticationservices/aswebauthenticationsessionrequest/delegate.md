---
title: "delegate"
path: /documentation/authenticationservices/aswebauthenticationsessionrequest/delegate
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsessionrequest/delegate
kind: property
module: Authentication Services
platforms: "macOS 10.15+"
---

# delegate

*Instance Property*

A delegate that the session request instance informs about authentication completion.

**Availability:** macOS 10.15+

```swift
weak var delegate: (any ASWebAuthenticationSessionRequestDelegate)? { get set }
```

## See Also

### Indicating completion

- [`ASWebAuthenticationSessionRequestDelegate`](../aswebauthenticationsessionrequestdelegate.md) — An interface through which the session request can inform its delegate, which is typically a browser, about the outcome of the authentication attempt.
