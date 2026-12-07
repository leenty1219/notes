---
title: "appCategory"
path: /documentation/coretelephony/ctslicingmanager/slice/appcategory
url: https://developer.apple.com/documentation/coretelephony/ctslicingmanager/slice/appcategory
kind: property
module: Core Telephony
platforms: "iOS 26.3+, iPadOS 26.3+, Mac Catalyst 26.3+"
---

# appCategory

*Instance Property*

An application category associated with this network slice.

**Availability:** iOS 26.3+, iPadOS 26.3+, Mac Catalyst 26.3+

```swift
let appCategory: CTSlicingManager.AppCategory
```

## Discussion

This property identifies which type of application traffic the slice optimizes for, such as gaming, communication, or streaming.

## See Also

### Representing slice properties

- [`trafficClass`](trafficclass.md) — A traffic class that routes traffic through this network slice.
- [`networkInterfaceName`](networkinterfacename.md) — A network interface name associated with the slice.
