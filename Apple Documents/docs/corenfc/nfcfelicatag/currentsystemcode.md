---
title: "currentSystemCode"
path: /documentation/corenfc/nfcfelicatag/currentsystemcode
url: https://developer.apple.com/documentation/corenfc/nfcfelicatag/currentsystemcode
kind: property
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# currentSystemCode

*Instance Property*

The system code most recently selected by the reader session during a polling sequence.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
var currentSystemCode: Data { get }
```

## Discussion

The system code matches one of the entries in the array for the [`ISO18092 system codes for NFC Tag Reader Session`](../../bundleresources/entitlements/com.apple.developer.nfc.readersession.felica.systemcodes.md) information property list key.

## See Also

### Getting Current Information

- [`currentIDm`](currentidm.md) — The manufacturer identifier for the system currently selected by the reader session.
