---
title: "getBytes"
path: /documentation/coregraphics/cgdataprovidersequentialcallbacks/getbytes
url: https://developer.apple.com/documentation/coregraphics/cgdataprovidersequentialcallbacks/getbytes
kind: property
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# getBytes

*Instance Property*

A pointer to a function that copies data from the provider. For more information, see [`CGDataProviderGetBytesCallback`](../cgdataprovidergetbytescallback.md).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var getBytes: CGDataProviderGetBytesCallback?
```

## See Also

### Instance Properties

- [`releaseInfo`](releaseinfo.md) — A pointer to a function that handles clean-up for the data provider, or `NULL`. For more information, see [`CGDataProviderReleaseInfoCallback`](../cgdataproviderreleaseinfocallback.md).
- [`rewind`](rewind.md) — A pointer to a function Core Graphics calls to return the provider to the beginning of the data stream. For more information, see [`CGDataProviderRewindCallback`](../cgdataproviderrewindcallback.md).
- [`skipForward`](skipforward.md) — A pointer to a function that Core Graphics calls to advance the stream of data supplied by the provider.
- [`version`](version.md) — The version of this structure. It should be set to 0.
