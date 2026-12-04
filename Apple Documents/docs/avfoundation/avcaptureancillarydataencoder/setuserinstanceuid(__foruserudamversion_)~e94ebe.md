---
title: "setUserInstanceUID(_:forUserUDAMVersion:)"
path: /documentation/avfoundation/avcaptureancillarydataencoder/setuserinstanceuid(_:foruserudamversion:)
url: https://developer.apple.com/documentation/avfoundation/avcaptureancillarydataencoder/setuserinstanceuid(_:foruserudamversion:)
kind: method
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# setUserInstanceUID(_:forUserUDAMVersion:)

*Instance Method*

Set the UID and Version number for the user data.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
func setUserInstanceUID(_ uuid: UUID, forUserUDAMVersion version: NSNumber)
```

## Parameters

- `uuid`: The UUID for the SMPTE RDD 18 ancillary data instance
- `version`: The SMPTE RDD 18 User Defined Acquisition Metadata (UDAM) Set Version

## Discussion

Allows the user to set the instance and version of the ancillary data.
