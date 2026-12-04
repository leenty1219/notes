---
title: "complete(error:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/complete(error:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/complete(error:)
kind: method
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+"
---

# complete(error:)

*Instance Method*

Indicates the requested authorization failed.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+

```swift
func complete(error: any Error)
```

## Parameters

- `error`: An indication of why the authorization failed.

## See Also

### Completing a Request

- [`complete(authorizationResult:)`](complete(authorizationresult_)~248601.md)
- [`complete()`](complete().md) — Indicates the requested authorization completed with no output.
- [`complete(httpAuthorizationHeaders:)`](complete(httpauthorizationheaders_)~1bdd8c.md) — Indicates the requested authorization succeeded with tokens in the HTTP headers.
- [`complete(httpResponse:httpBody:)`](complete(httpresponse_httpbody_)~9abb54.md) — Indicates the requested authorization succeeded with an HTTP response.
