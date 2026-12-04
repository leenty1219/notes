---
title: "next()"
path: /documentation/avfoundation/avassetreaderoutput/provider/next()
url: https://developer.apple.com/documentation/avfoundation/avassetreaderoutput/provider/next()
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# next()

*Instance Method*

Returns the next piece of media data.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
nonisolated(nonsending) func next() async throws -> Payload?
```

## Return Value

Returns the next piece of media data with the specified Payload type. If no more media data is available, this method returns nil.

## Discussion

> **Throws**
>
> If the underlying reader encountered an error.

## See Also

### Reading media data

- [`captionsNotPresentInPreviousGroups(in:)`](captionsnotpresentinpreviousgroups(in_)~928b31.md) — Returns the set of captions that are present in the given group but were not present in any group previously vended by calls to next().
