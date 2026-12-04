---
title: "sidecarURL"
path: /documentation/avfoundation/avurlasset/sidecarurl
url: https://developer.apple.com/documentation/avfoundation/avurlasset/sidecarurl
kind: property
module: AVFoundation
platforms: "macOS 26.0+"
---

# sidecarURL

*Instance Property*

The sidecar URL used by the MediaExtension.

**Availability:** macOS 26.0+

```occ
@property (nonatomic, readonly, nullable) NSURL * sidecarURL;
```

## Discussion

The sidecar URL is returned only if the MediaExtension format reader supports sidecar files, and implements this property [MEFileInfo setSidecarFilename:]. Will return nil otherwise.

## See Also

### Accessing Media Extension properties

- [`mediaExtensionProperties`](mediaextensionproperties.md) — The properties of the media extension format reader that decodes the asset.
- [`AVMediaExtensionProperties`](../avmediaextensionproperties.md) — An object that describes a Media Extension.
