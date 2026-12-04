---
title: "PollingTimeSlot"
path: /documentation/corenfc/pollingtimeslot
url: https://developer.apple.com/documentation/corenfc/pollingtimeslot
kind: typealias
module: Core NFC
platforms: "iOS 13.0+ (deprecated 14.0), iPadOS 13.0+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0)"
---

# PollingTimeSlot

*Type Alias*

Constants that specify the maximum number of time slots.

**Availability:** iOS 13.0+ (deprecated 14.0), iPadOS 13.0+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0)

```swift
typealias PollingTimeSlot = NFCFeliCaPollingTimeSlot
```

## Topics

### Maximum Slots

- [`PollingTimeSlotMax1`](nfcfelicapollingtimeslot/pollingtimeslotmax1.md) — A constant that indicates a maximum of one slot. *(deprecated)*
- [`PollingTimeSlotMax2`](nfcfelicapollingtimeslot/pollingtimeslotmax2.md) — A constant that indicates a maximum of two slots. *(deprecated)*
- [`PollingTimeSlotMax4`](nfcfelicapollingtimeslot/pollingtimeslotmax4.md) — A constant that indicates a maximum of four slots. *(deprecated)*
- [`PollingTimeSlotMax8`](nfcfelicapollingtimeslot/pollingtimeslotmax8.md) — A constant that indicates a maximum of eight slots. *(deprecated)*
- [`PollingTimeSlotMax16`](nfcfelicapollingtimeslot/pollingtimeslotmax16.md) — A constant that indicates a maximum of sixteen slots. *(deprecated)*

## See Also

### Polling

- [`polling(systemCode:requestCode:timeSlot:completionHandler:)`](nfcfelicatag/polling(systemcode_requestcode_timeslot_completionhandler_)~2f9b9e.md) — Sends the Polling command as defined by FeliCa card specification to the tag.
- [`PollingRequestCode`](pollingrequestcode.md) — Codes that specify the type of the data to request when polling. *(deprecated)*
