---
title: "getBytePointer"
path: /documentation/coregraphics/cgdataproviderdirectcallbacks/getbytepointer
url: https://developer.apple.com/documentation/coregraphics/cgdataproviderdirectcallbacks/getbytepointer
kind: property
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# getBytePointer

*Instance Property*

A pointer to a function that returns a pointer to the provider’s data. For more information, see [`CGDataProviderGetBytePointerCallback`](../cgdataprovidergetbytepointercallback.md).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var getBytePointer: CGDataProviderGetBytePointerCallback?
```

## See Also

### Instance Properties

- [`getBytesAtPosition`](getbytesatposition.md) — A pointer to a function that copies data from the provider.
- [`releaseBytePointer`](releasebytepointer.md) — A pointer to a function that Core Graphics calls to release a pointer to the provider’s data. For more information, see [`CGDataProviderReleaseBytePointerCallback`](../cgdataproviderreleasebytepointercallback.md).
- [`releaseInfo`](releaseinfo.md) — A pointer to a function that handles clean-up for the data provider, or `NULL`. For more information, see [`CGDataProviderReleaseInfoCallback`](../cgdataproviderreleaseinfocallback.md).
- [`version`](version.md) — The version of this structure. It should be set to 0.
