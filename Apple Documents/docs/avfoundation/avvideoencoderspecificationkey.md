---
title: "AVVideoEncoderSpecificationKey"
path: /documentation/avfoundation/avvideoencoderspecificationkey
url: https://developer.apple.com/documentation/avfoundation/avvideoencoderspecificationkey
kind: var
module: AVFoundation
platforms: "macOS 10.10+"
---

# AVVideoEncoderSpecificationKey

*Global Variable*

The video encoder specification includes options for choosing a specific video encoder.

**Availability:** macOS 10.10+

```swift
let AVVideoEncoderSpecificationKey: String
```

## Discussion

The value for this key is a dictionary containing `kVTVideoEncoderSpecification_*` keys specified in the VideoToolbox framework. This key should be specified at the top level of an `AVVideoSettings` dictionary.
