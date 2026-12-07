---
title: "NFCNDEFStatus.notSupported"
path: /documentation/corenfc/nfcndefstatus/notsupported
url: https://developer.apple.com/documentation/corenfc/nfcndefstatus/notsupported
kind: case
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# NFCNDEFStatus.notSupported

*Case*

A status indicating that that tag isn’t an NDEF-formatted tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
case notSupported
```

## Discussion

You cannot perform read and write operations on the tag.

## See Also

### Statuses

- [`NFCNDEFStatus.readOnly`](readonly.md) — A status indicating that the tag supports reading NDEF message data only.
- [`NFCNDEFStatus.readWrite`](readwrite.md) — A status indicating that the tag supports reading and writing NDEF message data.
