---
title: "AVCaptureMetadataOutputObjectsDelegate"
path: /documentation/avfoundation/avcapturemetadataoutputobjectsdelegate
url: https://developer.apple.com/documentation/avfoundation/avcapturemetadataoutputobjectsdelegate
kind: protocol
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 13.0+, tvOS 17.0+"
---

# AVCaptureMetadataOutputObjectsDelegate

*Protocol*

Methods for receiving metadata produced by a metadata capture output.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 13.0+, tvOS 17.0+

```swift
protocol AVCaptureMetadataOutputObjectsDelegate : NSObjectProtocol
```

## Overview

The `AVCaptureMetadataOutputObjectsDelegate` protocol must be adopted by the delegate of an [`AVCaptureMetadataOutput`](avcapturemetadataoutput.md) object. The single method in this protocol is optional. The method allows a delegate to respond when a capture metadata output object receives relevant metadata objects through its connection.

The [`AVCaptureMetadataOutput`](avcapturemetadataoutput.md) object calls the methods of the delegate object on the dispatch queue associated with its [`metadataObjectsCallbackQueue`](avcapturemetadataoutput/metadataobjectscallbackqueue.md) property.

## Topics

### Processing emitted metadata objects

- [`metadataOutput(_:didOutput:from:)`](avcapturemetadataoutputobjectsdelegate/metadataoutput(__didoutput_from_)~9ea579.md) — Informs the delegate that the capture output object emitted new metadata objects.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Receiving captured metadata objects

- [`setMetadataObjectsDelegate(_:queue:)`](avcapturemetadataoutput/setmetadataobjectsdelegate(__queue_)~deb972.md) — Sets the delegate and dispatch queue to use handle callbacks.
- [`metadataObjectsDelegate`](avcapturemetadataoutput/metadataobjectsdelegate.md) — The delegate of the capture metadata output object.
- [`metadataObjectsCallbackQueue`](avcapturemetadataoutput/metadataobjectscallbackqueue.md) — The dispatch queue on which to execute the delegate’s methods.
