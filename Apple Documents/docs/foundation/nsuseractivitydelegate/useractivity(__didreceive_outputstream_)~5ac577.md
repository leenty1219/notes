---
title: "userActivity(_:didReceive:outputStream:)"
path: /documentation/foundation/nsuseractivitydelegate/useractivity(_:didreceive:outputstream:)
url: https://developer.apple.com/documentation/foundation/nsuseractivitydelegate/useractivity(_:didreceive:outputstream:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# userActivity(_:didReceive:outputStream:)

*Instance Method*

Notifies the user activity delegate that an input and output streams are available to open.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
optional func userActivity(_ userActivity: NSUserActivity, didReceive inputStream: InputStream, outputStream: OutputStream)
```

## Parameters

- `userActivity`: The user activity that is continuing on another device. This user activity’s [`supportsContinuationStreams`](../nsuseractivity/supportscontinuationstreams.md) property must be [`true`](../../swift/true.md).
- `inputStream`: The stream from which the originating app can read data written from the continuing app.
- `outputStream`: The stream to which the originating app writes data to be read by the continuing app.

## Discussion

If [`supportsContinuationStreams`](../nsuseractivity/supportscontinuationstreams.md) is [`true`](../../swift/true.md), the continuing app can request streams back to the originating app. This delegate callback is received with the streams from the continuing side. The streams are provided in an unopened state, and the delegate should open them immediately to start communicating with the continuing side.

Continuation streams are an optional feature of Handoff, and most user activities do not need them for successful continuation. When streams are needed, a simple request from the continuing app accompanied by a response from the originating app is enough for most continuation events.

## See Also

### Related Documentation

- [Handoff Programming Guide](https://developer.apple.com/library/archive/documentation/UserExperience/Conceptual/Handoff/HandoffFundamentals/HandoffFundamentals.html#//apple_ref/doc/uid/TP40014338)
