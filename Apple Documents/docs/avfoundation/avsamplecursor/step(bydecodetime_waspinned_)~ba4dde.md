---
title: "step(byDecodeTime:wasPinned:)"
path: /documentation/avfoundation/avsamplecursor/step(bydecodetime:waspinned:)
url: https://developer.apple.com/documentation/avfoundation/avsamplecursor/step(bydecodetime:waspinned:)
kind: method
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.10+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# step(byDecodeTime:wasPinned:)

*Instance Method*

Moves the cursor by a given delta time on the decode timeline.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.10+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func step(byDecodeTime deltaDecodeTime: CMTime, wasPinned outWasPinned: UnsafeMutablePointer<ObjCBool>?) -> CMTime
```

## Parameters

- `deltaDecodeTime`: The amount of time to move in the decode timeline.
- `outWasPinned`: The system sets the value of this pointer to [`true`](../../swift/true.md) if the cursor reaches the beginning or the end of the sample sequence before it reaches the requested time. You may specify `nil` if you’re not interested in this information.

## Return Value

The amount of time the cursor was moved along the decode timeline. Because sample cursors snap to sample boundaries when stepped, this value may not be equal to the specified time delta even if the cursor wasn’t pinned.

## See Also

### Navigating samples

- [`step(byPresentationTime:wasPinned:)`](step(bypresentationtime_waspinned_)~70509e.md) — Moves the cursor by a given delta time on the presentation timeline.
- [`stepInDecodeOrder(byCount:)`](stepindecodeorder(bycount_)~8d34fd.md) — Moves the cursor a given number of samples in decode order.
- [`stepInPresentationOrder(byCount:)`](stepinpresentationorder(bycount_)~e4ef91.md) — Moves the cursor a given number of samples in presentation order.
