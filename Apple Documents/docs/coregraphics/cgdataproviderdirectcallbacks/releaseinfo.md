---
title: "releaseInfo"
path: /documentation/coregraphics/cgdataproviderdirectcallbacks/releaseinfo
url: https://developer.apple.com/documentation/coregraphics/cgdataproviderdirectcallbacks/releaseinfo
kind: property
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# releaseInfo

*Instance Property*

A pointer to a function that handles clean-up for the data provider, or `NULL`. For more information, see [`CGDataProviderReleaseInfoCallback`](../cgdataproviderreleaseinfocallback.md).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var releaseInfo: CGDataProviderReleaseInfoCallback?
```

## See Also

### Instance Properties

- [`getBytePointer`](getbytepointer.md) — A pointer to a function that returns a pointer to the provider’s data. For more information, see [`CGDataProviderGetBytePointerCallback`](../cgdataprovidergetbytepointercallback.md).
- [`getBytesAtPosition`](getbytesatposition.md) — A pointer to a function that copies data from the provider.
- [`releaseBytePointer`](releasebytepointer.md) — A pointer to a function that Core Graphics calls to release a pointer to the provider’s data. For more information, see [`CGDataProviderReleaseBytePointerCallback`](../cgdataproviderreleasebytepointercallback.md).
- [`version`](version.md) — The version of this structure. It should be set to 0.
