---
title: "NFCPresentmentIntentAssertion.Error.systemNotAvailable"
path: /documentation/corenfc/nfcpresentmentintentassertion/error/systemnotavailable
url: https://developer.apple.com/documentation/corenfc/nfcpresentmentintentassertion/error/systemnotavailable
kind: case
module: Core NFC
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+"
---

# NFCPresentmentIntentAssertion.Error.systemNotAvailable

*Case*

The system is unavailable because it’s in the cool-down period.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+

```swift
case systemNotAvailable
```

## Discussion

CoreNFC enforces a cool-down period after one [`NFCPresentmentIntentAssertion`](../../nfcpresentmentintentassertion.md) invalidates and before you can acquire another one. If you receive this error, wait a short time before trying to acquire a new [`NFCPresentmentIntentAssertion`](../../nfcpresentmentintentassertion.md).

## See Also

### Presentment intent assertion errors

- [`NFCPresentmentIntentAssertion.Error.systemEligibilityFailed`](systemeligibilityfailed.md) — The current system isn’t eligible to use this service.
