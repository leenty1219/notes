---
title: "stopTrackingCaptureRequest(using:)"
path: /documentation/avfoundation/avcapturephotooutputreadinesscoordinator/stoptrackingcapturerequest(using:)
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutputreadinesscoordinator/stoptrackingcapturerequest(using:)
kind: method
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# stopTrackingCaptureRequest(using:)

*Instance Method*

Stop tracking the capture request represented by the specified photo setting’s unique identifier.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
func stopTrackingCaptureRequest(using settingsUniqueID: Int64)
```

## Parameters

- `settingsUniqueID`: The [`uniqueID`](../avcapturephotosettings/uniqueid.md) value of the related photo settings object.

## See Also

### Performing tracking requests

- [`startTrackingCaptureRequest(using:)`](starttrackingcapturerequest(using_)~c8d425.md) — Tracks a capture request that uses the specified photo settings.
