---
title: "alwaysCopiesSampleData"
path: /documentation/avfoundation/avassetreaderoutput/alwayscopiessampledata
url: https://developer.apple.com/documentation/avfoundation/avassetreaderoutput/alwayscopiessampledata
kind: property
module: AVFoundation
platforms: "iOS 5.0+ (deprecated 27.0), iPadOS 5.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# alwaysCopiesSampleData

*Instance Property*

A Boolean value that indicates whether the output vends copied sample data.

**Availability:** iOS 5.0+ (deprecated 27.0), iPadOS 5.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
var alwaysCopiesSampleData: Bool { get set }
```

## Discussion

The default value is [`true`](../../swift/true.md), which indicates that the output always provides copies of sample data to your app. This is the appropriate property value if you intend to modify the sample data it returns.

You can disable the default behavior by setting the value to [`false`](../../swift/false.md), which causes the output to vend buffers that may not be copies. Your app can reference these buffers, but it can’t modify them because the result of modifying a shared buffer isn’t defined. If you don’t need to modify the sample data, disabling copying may lead to performance improvements.

## See Also

### Configuring reading

- [`supportsRandomAccess`](supportsrandomaccess.md) — A Boolean value that indicates whether the output supports reconfiguring the time ranges it reads. *(deprecated)*
- [`reset(forReadingTimeRanges:)`](reset(forreadingtimeranges_)~830575.md) — Restarts reading with a new set of time ranges. *(deprecated)*
- [`markConfigurationAsFinal()`](markconfigurationasfinal().md) — Tells the output that it’s finished reconfiguring time ranges, and allows the asset reader to advance to a completed state. *(deprecated)*
