---
title: "downloadSize"
path: /documentation/backgroundassets/assetpack/downloadsize
url: https://developer.apple.com/documentation/backgroundassets/assetpack/downloadsize
kind: property
module: Background Assets
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# downloadSize

*Instance Property*

The size of the download file containing the asset pack in bytes.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
let downloadSize: Int
```

## Discussion

This is different than the installation size, which could be larger.

## See Also

### Downloading assets

- [`download(for:)`](download(for_)~b33931.md) — Creates a download object for the asset pack that you schedule using a download manager.
