---
title: "mediaExtensionProperties"
path: /documentation/avfoundation/avurlasset/mediaextensionproperties
url: https://developer.apple.com/documentation/avfoundation/avurlasset/mediaextensionproperties
kind: property
module: AVFoundation
platforms: "macOS 15.0+"
---

# mediaExtensionProperties

*Instance Property*

The properties of the media extension format reader that decodes the asset.

**Availability:** macOS 15.0+

```swift
var mediaExtensionProperties: AVMediaExtensionProperties? { get }
```

## Discussion

If the system decodes the asset using a MediaExtension format reader, the property value contains a valid object that describes the extension. Otherwise, this property value is `nil`.

## See Also

### Accessing Media Extension properties

- [`AVMediaExtensionProperties`](../avmediaextensionproperties.md) — An object that describes a Media Extension.
