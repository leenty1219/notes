---
title: "setRDD18AncillaryData(_:forTag:)"
path: /documentation/avfoundation/avcaptureancillarydataencoder/setrdd18ancillarydata(_:fortag:)
url: https://developer.apple.com/documentation/avfoundation/avcaptureancillarydataencoder/setrdd18ancillarydata(_:fortag:)
kind: method
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# setRDD18AncillaryData(_:forTag:)

*Instance Method*

Allows the user to add their own data to be encoded and transmitted using SMPTE RDD 18 standards.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
func setRDD18AncillaryData(_ data: Data, forTag tag: UInt16) throws
```

## Parameters

- `data`: The data to be encoded and transmitted
- `tag`: The SMPTE RDD 18 tag with value between 0xE011 and 0xFFFF or valid tags definded in SMPTE RDD 18:2021
