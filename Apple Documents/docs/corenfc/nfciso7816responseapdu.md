---
title: "NFCISO7816ResponseAPDU"
path: /documentation/corenfc/nfciso7816responseapdu
url: https://developer.apple.com/documentation/corenfc/nfciso7816responseapdu
kind: struct
module: Core NFC
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+"
---

# NFCISO7816ResponseAPDU

*Structure*

An object containing the response from the tag.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+

```swift
struct NFCISO7816ResponseAPDU
```

## Topics

### Response Data

- [`payload`](nfciso7816responseapdu/payload.md) — A data object that contains the response data.
- [`statusWord1`](nfciso7816responseapdu/statusword1.md) — The SW1 command-processing status byte.
- [`statusWord2`](nfciso7816responseapdu/statusword2.md) — The SW2 command-processing status byte.

## See Also

### Sending a Command

- [`sendCommand(apdu:resultHandler:)`](nfciso7816tag/sendcommand(apdu_resulthandler_)~6b5c17.md) — Sends an application protocol data unit (APDU) to the tag and receives a response APDU.
- [`sendCommand(apdu:completionHandler:)`](nfciso7816tag/sendcommand(apdu_completionhandler_)~480428.md) — Sends an application protocol data unit (APDU) to the tag and receives a response APDU.
- [`NFCISO7816APDU`](nfciso7816apdu.md) — An object representing an ISO 7816 application protocol data unit (APDU).
