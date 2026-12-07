---
title: "complete(httpAuthorizationHeaders:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/complete(httpauthorizationheaders:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/complete(httpauthorizationheaders:)
kind: method
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+"
---

# complete(httpAuthorizationHeaders:)

*Instance Method*

Indicates the requested authorization succeeded with tokens in the HTTP headers.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+

```swift
func complete(httpAuthorizationHeaders: [String : String])
```

## Parameters

- `httpAuthorizationHeaders`: The collection of tokens from the header.

## See Also

### Completing a Request

- [`complete(authorizationResult:)`](complete(authorizationresult_)~248601.md)
- [`complete()`](complete().md) — Indicates the requested authorization completed with no output.
- [`complete(httpResponse:httpBody:)`](complete(httpresponse_httpbody_)~9abb54.md) — Indicates the requested authorization succeeded with an HTTP response.
- [`complete(error:)`](complete(error_)~b60750.md) — Indicates the requested authorization failed.
