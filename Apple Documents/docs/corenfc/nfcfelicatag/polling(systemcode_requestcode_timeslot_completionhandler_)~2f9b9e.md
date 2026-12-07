---
title: "polling(systemCode:requestCode:timeSlot:completionHandler:)"
path: /documentation/corenfc/nfcfelicatag/polling(systemcode:requestcode:timeslot:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfcfelicatag/polling(systemcode:requestcode:timeslot:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# polling(systemCode:requestCode:timeSlot:completionHandler:)

*Instance Method*

Sends the Polling command as defined by FeliCa card specification to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func polling(systemCode: Data, requestCode: NFCFeliCaPollingRequestCode, timeSlot: NFCFeliCaPollingTimeSlot, completionHandler: @escaping @Sendable (Data, Data, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func polling(systemCode: Data, requestCode: NFCFeliCaPollingRequestCode, timeSlot: NFCFeliCaPollingTimeSlot) async throws -> (Data, Data)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## See Also

### Polling

- [`PollingRequestCode`](../pollingrequestcode.md) — Codes that specify the type of the data to request when polling. *(deprecated)*
- [`PollingTimeSlot`](../pollingtimeslot.md) — Constants that specify the maximum number of time slots. *(deprecated)*
