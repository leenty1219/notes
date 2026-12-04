---
title: "metadataObjectsDelegate"
path: /documentation/avfoundation/avcapturemetadataoutput/metadataobjectsdelegate
url: https://developer.apple.com/documentation/avfoundation/avcapturemetadataoutput/metadataobjectsdelegate
kind: property
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 13.0+, tvOS 17.0+"
---

# metadataObjectsDelegate

*Instance Property*

The delegate of the capture metadata output object.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 13.0+, tvOS 17.0+

```swift
var metadataObjectsDelegate: (any AVCaptureMetadataOutputObjectsDelegate)? { get }
```

## Discussion

The delegate object must conform to the [`AVCaptureMetadataOutputObjectsDelegate`](../avcapturemetadataoutputobjectsdelegate.md) protocol. The object in this property is used to process all metadata objects captured from the capture metadata output object’s connection.

To set the delegate object, you must use the [`setMetadataObjectsDelegate(_:queue:)`](setmetadataobjectsdelegate(__queue_)~deb972.md) method.

## See Also

### Receiving captured metadata objects

- [`setMetadataObjectsDelegate(_:queue:)`](setmetadataobjectsdelegate(__queue_)~deb972.md) — Sets the delegate and dispatch queue to use handle callbacks.
- [`metadataObjectsCallbackQueue`](metadataobjectscallbackqueue.md) — The dispatch queue on which to execute the delegate’s methods.
- [`AVCaptureMetadataOutputObjectsDelegate`](../avcapturemetadataoutputobjectsdelegate.md) — Methods for receiving metadata produced by a metadata capture output.
