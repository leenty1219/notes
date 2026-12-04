---
title: "processorCount"
path: /documentation/foundation/processinfo/processorcount
url: https://developer.apple.com/documentation/foundation/processinfo/processorcount
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# processorCount

*Instance Property*

The number of processing cores available on the computer.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var processorCount: Int { get }
```

## Discussion

This property value is equal to the result of entering the command `sysctl -n hw.ncpu` on the current system.

## See Also

### Getting computer information

- [`activeProcessorCount`](activeprocessorcount.md) — The number of active processing cores available on the computer.
- [`physicalMemory`](physicalmemory.md) — The amount of physical memory on the computer in bytes.
- [`isDeviceCertified(for:)`](isdevicecertified(for_)~4be9ba.md) — Indicates whether the device supports the requested performance tier.
- [`hasPerformanceProfile(_:)`](hasperformanceprofile(__)~68eed7.md) — Indicates whether an app is running under a known performance profile.
- [`systemUptime`](systemuptime.md) — The amount of time the system has been awake since the last time it was restarted.
