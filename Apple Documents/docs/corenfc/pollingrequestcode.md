---
title: "PollingRequestCode"
path: /documentation/corenfc/pollingrequestcode
url: https://developer.apple.com/documentation/corenfc/pollingrequestcode
kind: typealias
module: Core NFC
platforms: "iOS 13.0+ (deprecated 14.0), iPadOS 13.0+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0)"
---

# PollingRequestCode

*Type Alias*

Codes that specify the type of the data to request when polling.

**Availability:** iOS 13.0+ (deprecated 14.0), iPadOS 13.0+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0)

```swift
typealias PollingRequestCode = NFCFeliCaPollingRequestCode
```

## Topics

### Request Codes

- [`PollingRequestCodeNoRequest`](nfcfelicapollingrequestcode/pollingrequestcodenorequest.md) — A code that indicates no request. *(deprecated)*
- [`PollingRequestCodeSystemCode`](nfcfelicapollingrequestcode/pollingrequestcodesystemcode.md) — A code that indicates a system code request. *(deprecated)*
- [`PollingRequestCodeCommunicationPerformance`](nfcfelicapollingrequestcode/pollingrequestcodecommunicationperformance.md) — A code that indicates a communication performance request. *(deprecated)*

## See Also

### Polling

- [`polling(systemCode:requestCode:timeSlot:completionHandler:)`](nfcfelicatag/polling(systemcode_requestcode_timeslot_completionhandler_)~2f9b9e.md) — Sends the Polling command as defined by FeliCa card specification to the tag.
- [`PollingTimeSlot`](pollingtimeslot.md) — Constants that specify the maximum number of time slots. *(deprecated)*
