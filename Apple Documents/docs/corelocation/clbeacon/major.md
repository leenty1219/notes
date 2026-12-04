---
title: "major"
path: /documentation/corelocation/clbeacon/major
url: https://developer.apple.com/documentation/corelocation/clbeacon/major
kind: property
module: Core Location
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.15+"
---

# major

*Instance Property*

The major value that the observed beacon transmitted.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.15+

```swift
@NSCopying var major: NSNumber { get }
```

## Mentioned in

- [Determining the proximity to an iBeacon device](../determining-the-proximity-to-an-ibeacon-device.md)

## See Also

### Getting the beacon identity

- [`uuid`](uuid.md) — The UUID that the observed beacon transmitted.
- [`minor`](minor.md) — The minor value that the observed beacon transmitted.
- [`proximityUUID`](proximityuuid.md) — The proximity ID of the beacon. *(deprecated)*
