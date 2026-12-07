---
title: "cancelWithError(_:)"
path: /documentation/authenticationservices/aswebauthenticationsessionrequest/cancelwitherror(_:)
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsessionrequest/cancelwitherror(_:)
kind: method
module: Authentication Services
platforms: "macOS 10.15+"
---

# cancelWithError(_:)

*Instance Method*

Indicates that the browser canceled the authentication attempt.

**Availability:** macOS 10.15+

```swift
func cancelWithError(_ error: any Error)
```

## Parameters

- `error`: An error with domain [`ASWebAuthenticationSessionErrorDomain`](../aswebauthenticationsessionerrordomain.md) and a suitable code from [`ASWebAuthenticationSessionError.Code`](../aswebauthenticationsessionerror/code.md) that indicates the reason for the cancelation.

## Mentioned in

- [Supporting Single Sign-On in a Web Browser App](../supporting-single-sign-on-in-a-web-browser-app.md)

## Discussion

Call this method from your browser app when the authentication attempt fails to complete, for example because the user cancels it.

## See Also

### Finishing a request

- [`callback`](callback.md) — The callback to listen for, which completes the request.
- [`ASWebAuthenticationSession.Callback`](../aswebauthenticationsession/callback.md) — An object for evaluating navigation events in an authentication session.
- [`complete(withCallbackURL:)`](complete(withcallbackurl_)~4efe70.md) — Indicates that the browser successfully completed the authentication attempt.
