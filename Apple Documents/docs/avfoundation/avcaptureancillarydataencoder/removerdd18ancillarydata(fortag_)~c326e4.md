---
title: "removeRDD18AncillaryData(forTag:)"
path: /documentation/avfoundation/avcaptureancillarydataencoder/removerdd18ancillarydata(fortag:)
url: https://developer.apple.com/documentation/avfoundation/avcaptureancillarydataencoder/removerdd18ancillarydata(fortag:)
kind: method
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# removeRDD18AncillaryData(forTag:)

*Instance Method*

Allows the user to remove the ancillary data associated with the tag.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
func removeRDD18AncillaryData(forTag tag: UInt16)
```

## Parameters

- `tag`: The SMPTE RDD 18 tag with, value between 0xE011 and 0xFFFF or valid tags definded in SMPTE RDD 18:2021, for the data to be removed
