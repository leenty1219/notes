---
title: "stepInPresentationOrder(byCount:)"
path: /documentation/avfoundation/avsamplecursor/stepinpresentationorder(bycount:)
url: https://developer.apple.com/documentation/avfoundation/avsamplecursor/stepinpresentationorder(bycount:)
kind: method
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.10+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# stepInPresentationOrder(byCount:)

*Instance Method*

Moves the cursor a given number of samples in presentation order.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.10+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func stepInPresentationOrder(byCount stepCount: Int64) -> Int64
```

## Parameters

- `stepCount`: The number of samples to move across. If positive, step forward this many samples. If negative, step backward this many samples.

## Return Value

The number of samples the cursor traversed. If the cursor reaches the beginning or the end of the sample sequence before the requested number of samples was traversed, the absolute value of the result will be less than the absolute value of the specified step count.

## See Also

### Navigating samples

- [`step(byDecodeTime:wasPinned:)`](step(bydecodetime_waspinned_)~ba4dde.md) — Moves the cursor by a given delta time on the decode timeline.
- [`step(byPresentationTime:wasPinned:)`](step(bypresentationtime_waspinned_)~70509e.md) — Moves the cursor by a given delta time on the presentation timeline.
- [`stepInDecodeOrder(byCount:)`](stepindecodeorder(bycount_)~8d34fd.md) — Moves the cursor a given number of samples in decode order.
