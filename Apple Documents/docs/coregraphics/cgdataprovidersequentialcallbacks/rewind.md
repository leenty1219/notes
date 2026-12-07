---
title: "rewind"
path: /documentation/coregraphics/cgdataprovidersequentialcallbacks/rewind
url: https://developer.apple.com/documentation/coregraphics/cgdataprovidersequentialcallbacks/rewind
kind: property
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# rewind

*Instance Property*

A pointer to a function Core Graphics calls to return the provider to the beginning of the data stream. For more information, see [`CGDataProviderRewindCallback`](../cgdataproviderrewindcallback.md).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var rewind: CGDataProviderRewindCallback?
```

## See Also

### Instance Properties

- [`getBytes`](getbytes.md) — A pointer to a function that copies data from the provider. For more information, see [`CGDataProviderGetBytesCallback`](../cgdataprovidergetbytescallback.md).
- [`releaseInfo`](releaseinfo.md) — A pointer to a function that handles clean-up for the data provider, or `NULL`. For more information, see [`CGDataProviderReleaseInfoCallback`](../cgdataproviderreleaseinfocallback.md).
- [`skipForward`](skipforward.md) — A pointer to a function that Core Graphics calls to advance the stream of data supplied by the provider.
- [`version`](version.md) — The version of this structure. It should be set to 0.
