---
title: "performRequests(options:)"
path: /documentation/authenticationservices/asauthorizationcontroller/performrequests(options:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationcontroller/performrequests(options:)
kind: method
module: Authentication Services
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# performRequests(options:)

*Instance Method*

Starts the specified authorization flows during controller initialization.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func performRequests(options: ASAuthorizationController.RequestOptions = [])
```

## See Also

### Executing requests

- [`performRequests()`](performrequests().md) — Starts the specified authorization flows during controller initialization.
- [`performAutoFillAssistedRequests()`](performautofillassistedrequests().md) — Initiates the authorization flows for requests that support AutoFill presentation.
- [`cancel()`](cancel().md) — Cancels any active authorization requests.
- [`ASAuthorizationController.RequestOptions`](requestoptions.md) — Options that modify how a controller performs authorization requests.
