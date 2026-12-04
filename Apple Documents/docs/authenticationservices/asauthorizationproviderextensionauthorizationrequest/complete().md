---
title: "complete()"
path: /documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/complete()
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/complete()
kind: method
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+"
---

# complete()

*Instance Method*

Indicates the requested authorization completed with no output.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+

```swift
func complete()
```

## See Also

### Completing a Request

- [`complete(authorizationResult:)`](complete(authorizationresult_)~248601.md)
- [`complete(httpAuthorizationHeaders:)`](complete(httpauthorizationheaders_)~1bdd8c.md) — Indicates the requested authorization succeeded with tokens in the HTTP headers.
- [`complete(httpResponse:httpBody:)`](complete(httpresponse_httpbody_)~9abb54.md) — Indicates the requested authorization succeeded with an HTTP response.
- [`complete(error:)`](complete(error_)~b60750.md) — Indicates the requested authorization failed.
