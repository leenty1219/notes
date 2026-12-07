---
title: "credentialExport"
path: /documentation/authenticationservices/asauthorizationerror-swift.struct/credentialexport
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationerror-swift.struct/credentialexport
kind: property
module: Authentication Services
platforms: "iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, visionOS 2.2+"
---

# credentialExport

*Type Property*

The credential export request failed.

**Availability:** iOS 18.2+, iPadOS 18.2+, Mac Catalyst 18.2+, macOS 15.2+, visionOS 2.2+

```swift
static var credentialExport: ASAuthorizationError.Code { get }
```

## See Also

### Error Codes

- [`canceled`](canceled.md) — The user canceled the authorization attempt.
- [`failed`](failed.md) — The authorization attempt failed.
- [`invalidResponse`](invalidresponse.md) — The authorization request received an invalid response.
- [`notHandled`](nothandled.md) — The authorization request wasn’t handled.
- [`unknown`](unknown.md) — The authorization attempt failed for an unknown reason.
- [`credentialImport`](credentialimport.md) — The credential import request failed.
- [`ASAuthorizationError.Code`](code.md) — Codes that authorization errors can have.
