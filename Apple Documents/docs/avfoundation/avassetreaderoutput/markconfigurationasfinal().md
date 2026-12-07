---
title: "markConfigurationAsFinal()"
path: /documentation/avfoundation/avassetreaderoutput/markconfigurationasfinal()
url: https://developer.apple.com/documentation/avfoundation/avassetreaderoutput/markconfigurationasfinal()
kind: method
module: AVFoundation
platforms: "iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# markConfigurationAsFinal()

*Instance Method*

Tells the output that it’s finished reconfiguring time ranges, and allows the asset reader to advance to a completed state.

**Availability:** iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
func markConfigurationAsFinal()
```

## Discussion

When the value of the [`supportsRandomAccess`](supportsrandomaccess.md) property is [`true`](../../swift/true.md), the asset reader doesn’t advance to an [`AVAssetReader.Status.completed`](../avassetreader/status-swift.enum/completed.md) state until you call this method.

After you call this method, you can’t make further calls to the [`reset(forReadingTimeRanges:)`](reset(forreadingtimeranges_)~830575.md) method.

When the destination of the output’s media data is an [`AVAssetWriterInput`](../avassetwriterinput.md) that you configure for multi-pass encoding, an appropriate time to call this method is after the asset writer input indicates that it doesn’t require performing additional passes.

## See Also

### Configuring reading

- [`alwaysCopiesSampleData`](alwayscopiessampledata.md) — A Boolean value that indicates whether the output vends copied sample data. *(deprecated)*
- [`supportsRandomAccess`](supportsrandomaccess.md) — A Boolean value that indicates whether the output supports reconfiguring the time ranges it reads. *(deprecated)*
- [`reset(forReadingTimeRanges:)`](reset(forreadingtimeranges_)~830575.md) — Restarts reading with a new set of time ranges. *(deprecated)*
