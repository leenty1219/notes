---
title: "skipForward"
path: /documentation/coregraphics/cgdataprovidersequentialcallbacks/skipforward
url: https://developer.apple.com/documentation/coregraphics/cgdataprovidersequentialcallbacks/skipforward
kind: property
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# skipForward

*Instance Property*

A pointer to a function that Core Graphics calls to advance the stream of data supplied by the provider.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var skipForward: CGDataProviderSkipForwardCallback?
```

## See Also

### Instance Properties

- [`getBytes`](getbytes.md) — A pointer to a function that copies data from the provider. For more information, see [`CGDataProviderGetBytesCallback`](../cgdataprovidergetbytescallback.md).
- [`releaseInfo`](releaseinfo.md) — A pointer to a function that handles clean-up for the data provider, or `NULL`. For more information, see [`CGDataProviderReleaseInfoCallback`](../cgdataproviderreleaseinfocallback.md).
- [`rewind`](rewind.md) — A pointer to a function Core Graphics calls to return the provider to the beginning of the data stream. For more information, see [`CGDataProviderRewindCallback`](../cgdataproviderrewindcallback.md).
- [`version`](version.md) — The version of this structure. It should be set to 0.
