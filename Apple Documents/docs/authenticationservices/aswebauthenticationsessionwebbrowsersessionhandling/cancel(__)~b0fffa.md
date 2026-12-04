---
title: "cancel(_:)"
path: /documentation/authenticationservices/aswebauthenticationsessionwebbrowsersessionhandling/cancel(_:)
url: https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsessionwebbrowsersessionhandling/cancel(_:)
kind: method
module: Authentication Services
platforms: "macOS 10.15+"
---

# cancel(_:)

*Instance Method*

Cancels the process of handling the given request.

**Availability:** macOS 10.15+

```swift
func cancel(_ request: ASWebAuthenticationSessionRequest!)
```

## Parameters

- `request`: The request to cancel.

## Mentioned in

- [Supporting Single Sign-On in a Web Browser App](../supporting-single-sign-on-in-a-web-browser-app.md)

## Discussion

Your browser app implements this method to accept cancellation requests from the initiating app.

When you’ve finished your app’s teardown activities in your implementation of this method, call [`cancelWithError(_:)`](../aswebauthenticationsessionrequest/cancelwitherror(__)~ff78bb.md) on the provided request object. Use [`ASWebAuthenticationSessionErrorDomain`](../aswebauthenticationsessionerrordomain.md) for the error domain and [`ASWebAuthenticationSessionError.Code.canceledLogin`](../aswebauthenticationsessionerror/code/canceledlogin.md) for the error code, unless another error happened that you need to communicate to the system.

## See Also

### Starting and Stopping a Session Request

- [`begin(_:)`](begin(__)~388974.md) — Handles the given session request from an app.
- [`ASWebAuthenticationSessionRequest`](../aswebauthenticationsessionrequest.md) — A login session request that a web browser receives from an app.
