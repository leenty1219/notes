---
title: "releaseBytePointer"
path: /documentation/coregraphics/cgdataproviderdirectcallbacks/releasebytepointer
url: https://developer.apple.com/documentation/coregraphics/cgdataproviderdirectcallbacks/releasebytepointer
kind: property
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# releaseBytePointer

*Instance Property*

A pointer to a function that Core Graphics calls to release a pointer to the provider’s data. For more information, see [`CGDataProviderReleaseBytePointerCallback`](../cgdataproviderreleasebytepointercallback.md).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var releaseBytePointer: CGDataProviderReleaseBytePointerCallback?
```

## See Also

### Instance Properties

- [`getBytePointer`](getbytepointer.md) — A pointer to a function that returns a pointer to the provider’s data. For more information, see [`CGDataProviderGetBytePointerCallback`](../cgdataprovidergetbytepointercallback.md).
- [`getBytesAtPosition`](getbytesatposition.md) — A pointer to a function that copies data from the provider.
- [`releaseInfo`](releaseinfo.md) — A pointer to a function that handles clean-up for the data provider, or `NULL`. For more information, see [`CGDataProviderReleaseInfoCallback`](../cgdataproviderreleaseinfocallback.md).
- [`version`](version.md) — The version of this structure. It should be set to 0.
