---
title: "invalidResponse"
path: /documentation/authenticationservices/asauthorizationerror-swift.struct/invalidresponse
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationerror-swift.struct/invalidresponse
kind: property
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# invalidResponse

*Type Property*

The authorization request received an invalid response.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static var invalidResponse: ASAuthorizationError.Code { get }
```

## See Also

### Error Codes

- [`canceled`](canceled.md) — The user canceled the authorization attempt.
- [`failed`](failed.md) — The authorization attempt failed.
- [`notHandled`](nothandled.md) — The authorization request wasn’t handled.
- [`unknown`](unknown.md) — The authorization attempt failed for an unknown reason.
- [`credentialExport`](credentialexport.md) — The credential export request failed.
- [`credentialImport`](credentialimport.md) — The credential import request failed.
- [`ASAuthorizationError.Code`](code.md) — Codes that authorization errors can have.
