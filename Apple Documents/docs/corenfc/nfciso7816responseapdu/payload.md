---
title: "payload"
path: /documentation/corenfc/nfciso7816responseapdu/payload
url: https://developer.apple.com/documentation/corenfc/nfciso7816responseapdu/payload
kind: property
module: Core NFC
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+"
---

# payload

*Instance Property*

A data object that contains the response data.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+

```swift
var payload: Data?
```

## Discussion

The data may be empty even if [`sendCommand(apdu:resultHandler:)`](../nfciso7816tag/sendcommand(apdu_resulthandler_)~6b5c17.md) completes successfully.

## See Also

### Response Data

- [`statusWord1`](statusword1.md) — The SW1 command-processing status byte.
- [`statusWord2`](statusword2.md) — The SW2 command-processing status byte.
