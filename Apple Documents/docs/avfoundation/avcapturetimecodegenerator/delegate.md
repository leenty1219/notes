---
title: "delegate"
path: /documentation/avfoundation/avcapturetimecodegenerator/delegate
url: https://developer.apple.com/documentation/avfoundation/avcapturetimecodegenerator/delegate
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# delegate

*Instance Property*

The delegate that receives timecode updates from the timecode generator.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var delegate: (any AVCaptureTimecodeGeneratorDelegate)? { get }
```

## Discussion

You can use your [`delegate`](delegate.md) to receive real-time timecode updates. Implement the `timecodeGenerator:didReceiveUpdate:` method in your delegate to handle updates.

## See Also

### Handling delegate callbacks

- [`delegateCallbackQueue`](delegatecallbackqueue.md) — The dispatch queue on which delegate callbacks are invoked.
