---
title: "networkInterfaceName"
path: /documentation/coretelephony/ctslicingmanager/slice/networkinterfacename
url: https://developer.apple.com/documentation/coretelephony/ctslicingmanager/slice/networkinterfacename
kind: property
module: Core Telephony
platforms: "iOS 26.3+, iPadOS 26.3+, Mac Catalyst 26.3+"
---

# networkInterfaceName

*Instance Property*

A network interface name associated with the slice.

**Availability:** iOS 26.3+, iPadOS 26.3+, Mac Catalyst 26.3+

```swift
let networkInterfaceName: String
```

## Discussion

This property contains the system name of the network interface that handles traffic for this network slice, such as “pdp_ip0”.

## See Also

### Representing slice properties

- [`appCategory`](appcategory.md) — An application category associated with this network slice.
- [`trafficClass`](trafficclass.md) — A traffic class that routes traffic through this network slice.
