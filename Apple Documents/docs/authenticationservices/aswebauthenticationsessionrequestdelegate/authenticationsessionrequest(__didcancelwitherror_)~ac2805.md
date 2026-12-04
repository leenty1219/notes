---
title: "authenticationSessionRequest(_:didCancelWithError:)"
path: /documentation/authenticationservices/aswebauthenticationsessionrequestdelegate/authenticationsessionrequest(_:didcancelwitherror:)
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsessionrequestdelegate/authenticationsessionrequest(_:didcancelwitherror:)
kind: method
module: Authentication Services
platforms: "macOS 10.15+"
---

# authenticationSessionRequest(_:didCancelWithError:)

*Instance Method*

Tells the delegate, typically a browser, that the authentication was canceled.

**Availability:** macOS 10.15+

```swift
optional func authenticationSessionRequest(_ authenticationSessionRequest: ASWebAuthenticationSessionRequest, didCancelWithError error: any Error)
```

## Parameters

- `authenticationSessionRequest`: The request sending the message.
- `error`: An error that indicates the reason for the cancelation.

## See Also

### Responding to Completion Events

- [`authenticationSessionRequest(_:didCompleteWithCallbackURL:)`](authenticationsessionrequest(__didcompletewithcallbackurl_)~a14096.md) — Tells the delegate, typically a browser, that the authentication completed successfully.
