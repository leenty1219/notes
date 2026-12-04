---
title: "supportsRandomAccess"
path: /documentation/avfoundation/avassetreaderoutput/supportsrandomaccess
url: https://developer.apple.com/documentation/avfoundation/avassetreaderoutput/supportsrandomaccess
kind: property
module: AVFoundation
platforms: "iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# supportsRandomAccess

*Instance Property*

A Boolean value that indicates whether the output supports reconfiguring the time ranges it reads.

**Availability:** iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
var supportsRandomAccess: Bool { get set }
```

## Discussion

The default value is [`false`](../../swift/false.md), which means you can’t reconfigure the output after reading begins. This setting may result in more efficient reading, particularly when you’re using multiple asset reader outputs.

A value of [`true`](../../swift/true.md) indicates that you can reconfigure the output’s time ranges after reading begins by calling the [`reset(forReadingTimeRanges:)`](reset(forreadingtimeranges_)~830575.md) method. This setting also prevents the asset reader from progressing to a completed state until you call the [`markConfigurationAsFinal()`](markconfigurationasfinal().md) method.

You can’t set this value after you call [`startReading()`](../avassetreader/startreading().md) on the asset reader.

## See Also

### Configuring reading

- [`alwaysCopiesSampleData`](alwayscopiessampledata.md) — A Boolean value that indicates whether the output vends copied sample data. *(deprecated)*
- [`reset(forReadingTimeRanges:)`](reset(forreadingtimeranges_)~830575.md) — Restarts reading with a new set of time ranges. *(deprecated)*
- [`markConfigurationAsFinal()`](markconfigurationasfinal().md) — Tells the output that it’s finished reconfiguring time ranges, and allows the asset reader to advance to a completed state. *(deprecated)*
