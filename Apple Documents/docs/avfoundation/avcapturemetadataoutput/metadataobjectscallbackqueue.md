---
title: "metadataObjectsCallbackQueue"
path: /documentation/avfoundation/avcapturemetadataoutput/metadataobjectscallbackqueue
url: https://developer.apple.com/documentation/avfoundation/avcapturemetadataoutput/metadataobjectscallbackqueue
kind: property
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 13.0+, tvOS 17.0+"
---

# metadataObjectsCallbackQueue

*Instance Property*

The dispatch queue on which to execute the delegate’s methods.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 13.0+, tvOS 17.0+

```swift
var metadataObjectsCallbackQueue: dispatch_queue_t? { get }
```

## Discussion

To set the dispatch queue, you must use the [`setMetadataObjectsDelegate(_:queue:)`](setmetadataobjectsdelegate(__queue_)~deb972.md) method.

## See Also

### Receiving captured metadata objects

- [`setMetadataObjectsDelegate(_:queue:)`](setmetadataobjectsdelegate(__queue_)~deb972.md) — Sets the delegate and dispatch queue to use handle callbacks.
- [`metadataObjectsDelegate`](metadataobjectsdelegate.md) — The delegate of the capture metadata output object.
- [`AVCaptureMetadataOutputObjectsDelegate`](../avcapturemetadataoutputobjectsdelegate.md) — Methods for receiving metadata produced by a metadata capture output.
