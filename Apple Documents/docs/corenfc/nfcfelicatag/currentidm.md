---
title: "currentIDm"
path: /documentation/corenfc/nfcfelicatag/currentidm
url: https://developer.apple.com/documentation/corenfc/nfcfelicatag/currentidm
kind: property
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# currentIDm

*Instance Property*

The manufacturer identifier for the system currently selected by the reader session.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
var currentIDm: Data { get }
```

## Discussion

The reader session updates [`currentIDm`](currentidm.md) each time your app calls the [`polling(systemCode:requestCode:timeSlot:completionHandler:)`](polling(systemcode_requestcode_timeslot_completionhandler_)~2f9b9e.md) method. The data contained in [`currentIDm`](currentidm.md) is empty when the system selection fails.

## See Also

### Getting Current Information

- [`currentSystemCode`](currentsystemcode.md) — The system code most recently selected by the reader session during a polling sequence.
