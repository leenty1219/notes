---
title: "cancel()"
path: /documentation/authenticationservices/asauthorizationcontroller/cancel()
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationcontroller/cancel()
kind: method
module: Authentication Services
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 18.0+, visionOS 1.0+"
---

# cancel()

*Instance Method*

Cancels any active authorization requests.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 18.0+, visionOS 1.0+

```swift
func cancel()
```

## Discussion

If calling this method cancels an active authorization request, the authorization controller calls its delegate’s [`authorizationController(controller:didCompleteWithError:)`](../asauthorizationcontrollerdelegate/authorizationcontroller(controller_didcompletewitherror_)~dd6acb.md) method.

## See Also

### Executing requests

- [`performRequests()`](performrequests().md) — Starts the specified authorization flows during controller initialization.
- [`performRequests(options:)`](performrequests(options_)~536629.md) — Starts the specified authorization flows during controller initialization.
- [`performAutoFillAssistedRequests()`](performautofillassistedrequests().md) — Initiates the authorization flows for requests that support AutoFill presentation.
- [`ASAuthorizationController.RequestOptions`](requestoptions.md) — Options that modify how a controller performs authorization requests.
