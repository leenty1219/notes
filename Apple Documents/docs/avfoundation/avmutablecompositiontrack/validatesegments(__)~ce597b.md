---
title: "validateSegments(_:)"
path: /documentation/avfoundation/avmutablecompositiontrack/validatesegments(_:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecompositiontrack/validatesegments(_:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# validateSegments(_:)

*Instance Method*

Returns a Boolean value that indicates whether a given array of track segments conform to the timing rules for a composition track.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func validateSegments(_ trackSegments: [AVCompositionTrackSegment]) throws
```

## Parameters

- `trackSegments`: The track segments to validate.
