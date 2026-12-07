---
title: "authenticationSessionRequest(_:didCompleteWithCallbackURL:)"
path: /documentation/authenticationservices/aswebauthenticationsessionrequestdelegate/authenticationsessionrequest(_:didcompletewithcallbackurl:)
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsessionrequestdelegate/authenticationsessionrequest(_:didcompletewithcallbackurl:)
kind: method
module: Authentication Services
platforms: "macOS 10.15+"
---

# authenticationSessionRequest(_:didCompleteWithCallbackURL:)

*Instance Method*

Tells the delegate, typically a browser, that the authentication completed successfully.

**Availability:** macOS 10.15+

```swift
optional func authenticationSessionRequest(_ authenticationSessionRequest: ASWebAuthenticationSessionRequest, didCompleteWithCallbackURL callbackURL: URL)
```

## Parameters

- `authenticationSessionRequest`: The request sending the message.
- `callbackURL`: A URL using the scheme indicated by the request’s [`callbackURLScheme`](../aswebauthenticationsessionrequest/callbackurlscheme.md) property that indicates the outcome of the authentication attempt.

## See Also

### Responding to Completion Events

- [`authenticationSessionRequest(_:didCancelWithError:)`](authenticationsessionrequest(__didcancelwitherror_)~ac2805.md) — Tells the delegate, typically a browser, that the authentication was canceled.
