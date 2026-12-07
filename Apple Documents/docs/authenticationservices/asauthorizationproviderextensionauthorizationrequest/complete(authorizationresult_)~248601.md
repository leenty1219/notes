---
title: "complete(authorizationResult:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/complete(authorizationresult:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/complete(authorizationresult:)
kind: method
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+"
---

# complete(authorizationResult:)

*Instance Method*

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+

```swift
func complete(authorizationResult: ASAuthorizationProviderExtensionAuthorizationResult)
```

## See Also

### Completing a Request

- [`complete()`](complete().md) — Indicates the requested authorization completed with no output.
- [`complete(httpAuthorizationHeaders:)`](complete(httpauthorizationheaders_)~1bdd8c.md) — Indicates the requested authorization succeeded with tokens in the HTTP headers.
- [`complete(httpResponse:httpBody:)`](complete(httpresponse_httpbody_)~9abb54.md) — Indicates the requested authorization succeeded with an HTTP response.
- [`complete(error:)`](complete(error_)~b60750.md) — Indicates the requested authorization failed.
