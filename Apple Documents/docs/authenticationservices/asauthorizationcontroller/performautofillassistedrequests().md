---
title: "performAutoFillAssistedRequests()"
path: /documentation/authenticationservices/asauthorizationcontroller/performautofillassistedrequests()
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationcontroller/performautofillassistedrequests()
kind: method
module: Authentication Services
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+"
---

# performAutoFillAssistedRequests()

*Instance Method*

Initiates the authorization flows for requests that support AutoFill presentation.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+

```swift
func performAutoFillAssistedRequests()
```

## Mentioned in

- [Authenticating people by using passkeys in browser apps](../authenticating-people-by-using-passkeys-in-browser-apps.md)
- [Supporting passkeys](../supporting-passkeys.md)

## Discussion

The authorization controller presents a user interface when a text field with the appropriate text content type obtains focus.

Upon completion, the authorization controller calls its delegate to report success or failure.

## See Also

### Executing requests

- [`performRequests()`](performrequests().md) — Starts the specified authorization flows during controller initialization.
- [`performRequests(options:)`](performrequests(options_)~536629.md) — Starts the specified authorization flows during controller initialization.
- [`cancel()`](cancel().md) — Cancels any active authorization requests.
- [`ASAuthorizationController.RequestOptions`](requestoptions.md) — Options that modify how a controller performs authorization requests.
