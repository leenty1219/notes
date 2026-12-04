---
title: "complete(httpResponse:httpBody:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/complete(httpresponse:httpbody:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/complete(httpresponse:httpbody:)
kind: method
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+"
---

# complete(httpResponse:httpBody:)

*Instance Method*

Indicates the requested authorization succeeded with an HTTP response.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+

```swift
func complete(httpResponse: HTTPURLResponse, httpBody: Data?)
```

## Parameters

- `httpResponse`: The metadata associated with the HTTP response.
- `httpBody`: The body of the HTTP response.

## See Also

### Completing a Request

- [`complete(authorizationResult:)`](complete(authorizationresult_)~248601.md)
- [`complete()`](complete().md) — Indicates the requested authorization completed with no output.
- [`complete(httpAuthorizationHeaders:)`](complete(httpauthorizationheaders_)~1bdd8c.md) — Indicates the requested authorization succeeded with tokens in the HTTP headers.
- [`complete(error:)`](complete(error_)~b60750.md) — Indicates the requested authorization failed.
