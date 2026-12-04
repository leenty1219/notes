---
title: "uuid"
path: /documentation/corelocation/clbeacon/uuid
url: https://developer.apple.com/documentation/corelocation/clbeacon/uuid
kind: property
module: Core Location
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+"
---

# uuid

*Instance Property*

The UUID that the observed beacon transmitted.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+

```swift
var uuid: UUID { get }
```

## Mentioned in

- [Determining the proximity to an iBeacon device](../determining-the-proximity-to-an-ibeacon-device.md)

## Discussion

The UUID is the most significant beacon identity characteristic.  Multiple beacon can transmit the same UUID.

## See Also

### Getting the beacon identity

- [`major`](major.md) — The major value that the observed beacon transmitted.
- [`minor`](minor.md) — The minor value that the observed beacon transmitted.
- [`proximityUUID`](proximityuuid.md) — The proximity ID of the beacon. *(deprecated)*
