---
title: "trafficClass"
path: /documentation/coretelephony/ctslicingmanager/slice/trafficclass
url: https://developer.apple.com/documentation/coretelephony/ctslicingmanager/slice/trafficclass
kind: property
module: Core Telephony
platforms: "iOS 26.3+, iPadOS 26.3+, Mac Catalyst 26.3+"
---

# trafficClass

*Instance Property*

A traffic class that routes traffic through this network slice.

**Availability:** iOS 26.3+, iPadOS 26.3+, Mac Catalyst 26.3+

```swift
let trafficClass: CTSlicingManager.TrafficClass?
```

## Discussion

The traffic class indicates the quality of service characteristics for the slice, such as voice, video, or background data. When the network slice doesn’t have a specific traffic class restriction, this property returns [`CTSlicingManager.TrafficClass.any`](../trafficclass/any.md), indicating the slice can handle all types of network traffic.

## See Also

### Representing slice properties

- [`appCategory`](appcategory.md) — An application category associated with this network slice.
- [`networkInterfaceName`](networkinterfacename.md) — A network interface name associated with the slice.
