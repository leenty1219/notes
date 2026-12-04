---
title: "CBCharacteristicWriteType.withResponse"
path: /documentation/corebluetooth/cbcharacteristicwritetype/withresponse
url: https://developer.apple.com/documentation/corebluetooth/cbcharacteristicwritetype/withresponse
kind: case
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CBCharacteristicWriteType.withResponse

*Case*

Write a characteristic value, with a response from the peripheral to indicate whether the write was successful.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
case withResponse
```

## Discussion

If the write is unsuccessful, the peripheral responds with an error that details the cause of the failure.

## See Also

### Write Types

- [`CBCharacteristicWriteType.withoutResponse`](withoutresponse.md) — Write a characteristic value, without any response from the peripheral to indicate whether the write was successful.
