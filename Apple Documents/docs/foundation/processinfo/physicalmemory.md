---
title: "physicalMemory"
path: /documentation/foundation/processinfo/physicalmemory
url: https://developer.apple.com/documentation/foundation/processinfo/physicalmemory
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# physicalMemory

*Instance Property*

The amount of physical memory on the computer in bytes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var physicalMemory: UInt64 { get }
```

## See Also

### Getting computer information

- [`processorCount`](processorcount.md) — The number of processing cores available on the computer.
- [`activeProcessorCount`](activeprocessorcount.md) — The number of active processing cores available on the computer.
- [`isDeviceCertified(for:)`](isdevicecertified(for_)~4be9ba.md) — Indicates whether the device supports the requested performance tier.
- [`hasPerformanceProfile(_:)`](hasperformanceprofile(__)~68eed7.md) — Indicates whether an app is running under a known performance profile.
- [`systemUptime`](systemuptime.md) — The amount of time the system has been awake since the last time it was restarted.
