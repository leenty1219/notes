---
title: "externalStorageDevices"
path: /documentation/avfoundation/avexternalstoragedevicediscoverysession/externalstoragedevices
url: https://developer.apple.com/documentation/avfoundation/avexternalstoragedevicediscoverysession/externalstoragedevices
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# externalStorageDevices

*Instance Property*

An array of external storage devices the session updates as individual devices connect or disconnect from the system.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
var externalStorageDevices: [AVExternalStorageDevice] { get }
```

## Discussion

Your app can monitor the changes to this array with a key-value observation.
