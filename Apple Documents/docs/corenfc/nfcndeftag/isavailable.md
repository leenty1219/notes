---
title: "isAvailable"
path: /documentation/corenfc/nfcndeftag/isavailable
url: https://developer.apple.com/documentation/corenfc/nfcndeftag/isavailable
kind: property
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# isAvailable

*Instance Property*

A Boolean value that determines whether the NDEF tag is available in the current reader session.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
var isAvailable: Bool { get }
```

## Discussion

A tag removed from the RF field becomes unavailable, and a tag in a disconnected state is also unavailable.

## See Also

### Getting the Tag Status

- [`queryNDEFStatus(completionHandler:)`](queryndefstatus(completionhandler_)~9341b0.md) — Asks the reader session for the NDEF support status of the tag.
- [`NFCNDEFStatus`](../nfcndefstatus.md) — Constants that indicate status for an NDEF tag.
