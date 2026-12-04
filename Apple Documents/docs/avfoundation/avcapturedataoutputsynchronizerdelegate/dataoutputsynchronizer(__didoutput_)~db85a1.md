---
title: "dataOutputSynchronizer(_:didOutput:)"
path: /documentation/avfoundation/avcapturedataoutputsynchronizerdelegate/dataoutputsynchronizer(_:didoutput:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedataoutputsynchronizerdelegate/dataoutputsynchronizer(_:didoutput:)
kind: method
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# dataOutputSynchronizer(_:didOutput:)

*Instance Method*

Provides a collection of synchronized capture data to the delegate.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
func dataOutputSynchronizer(_ synchronizer: AVCaptureDataOutputSynchronizer, didOutput synchronizedDataCollection: AVCaptureSynchronizedDataCollection)
```

## Parameters

- `synchronizer`: The synchronizer object delivering synchronized data.
- `synchronizedDataCollection`: A collection of data samples, one for each capture output governed by the data output synchronizer for which capture data is ready.

## Discussion

Use the data collection’s [`synchronizedData(for:)`](../avcapturesynchronizeddatacollection/synchronizeddata(for_)~f7f4e9.md) method (or equivalent [`subscript(_:)`](../avcapturesynchronizeddatacollection/subscript(__)~a99b68.md) operator) to retrieve the captured data corresponding to each capture output.
