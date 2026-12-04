---
title: "rdd18UserItems"
path: /documentation/avfoundation/avcaptureancillarydatauserkey/rdd18useritems
url: https://developer.apple.com/documentation/avfoundation/avcaptureancillarydatauserkey/rdd18useritems
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# rdd18UserItems

*Type Property*

An AVCaptureAncillaryDataEncoder key corresponding with RDD18 user defined metadata

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
static let rdd18UserItems: AVCaptureAncillaryDataUserKey
```

## Discussion

Clients may inspect the user metadata with `AVCaptureAncillaryDataEncoder\currentUserDefinedAncillaryData` and set it with `AVCaptureAncillaryDataEncoder\setRDD18AncillaryData:forTag:error:` `AVCaptureAncillaryDataEncoder\setRDD18AncillaryDataString:forTag:error:` or remove it with `AVCaptureAncillaryDataEncoder\removeRDD18AncillaryDataForTag:`
