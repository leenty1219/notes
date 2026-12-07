---
title: "polling(systemCode:requestCode:timeSlot:resultHandler:)"
path: /documentation/corenfc/nfcfelicatag/polling(systemcode:requestcode:timeslot:resulthandler:)
url: https://developer.apple.com/documentation/corenfc/nfcfelicatag/polling(systemcode:requestcode:timeslot:resulthandler:)
kind: method
module: Core NFC
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+"
---

# polling(systemCode:requestCode:timeSlot:resultHandler:)

*Instance Method*

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+

```swift
@preconcurrency func polling(systemCode: Data, requestCode: NFCFeliCaPollingRequestCode, timeSlot: NFCFeliCaPollingTimeSlot, resultHandler: @escaping @Sendable (Result<NFCFeliCaPollingResponse, any Error>) -> Void)
```
