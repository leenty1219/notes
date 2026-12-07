---
title: "complete(withCallbackURL:)"
path: /documentation/authenticationservices/aswebauthenticationsessionrequest/complete(withcallbackurl:)
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsessionrequest/complete(withcallbackurl:)
kind: method
module: Authentication Services
platforms: "macOS 10.15+"
---

# complete(withCallbackURL:)

*Instance Method*

Indicates that the browser successfully completed the authentication attempt.

**Availability:** macOS 10.15+

```swift
func complete(withCallbackURL url: URL)
```

## Parameters

- `url`: A URL using the scheme indicated by the request’s [`callbackURLScheme`](callbackurlscheme.md) property that indicates the outcome of the authentication attempt.

## Mentioned in

- [Supporting Single Sign-On in a Web Browser App](../supporting-single-sign-on-in-a-web-browser-app.md)

## Discussion

Call this method from your browser app when the authentication attempt completes to report the result of the attempt using the callback URL.

## See Also

### Finishing a request

- [`callback`](callback.md) — The callback to listen for, which completes the request.
- [`ASWebAuthenticationSession.Callback`](../aswebauthenticationsession/callback.md) — An object for evaluating navigation events in an authentication session.
- [`cancelWithError(_:)`](cancelwitherror(__)~ff78bb.md) — Indicates that the browser canceled the authentication attempt.
