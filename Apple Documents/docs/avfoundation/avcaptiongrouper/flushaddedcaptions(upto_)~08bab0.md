---
title: "flushAddedCaptions(upTo:)"
path: /documentation/avfoundation/avcaptiongrouper/flushaddedcaptions(upto:)
url: https://developer.apple.com/documentation/avfoundation/avcaptiongrouper/flushaddedcaptions(upto:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# flushAddedCaptions(upTo:)

*Instance Method*

Creates caption groups for the captions you enqueue up to the time.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
func flushAddedCaptions(upTo upToTime: CMTime) -> [AVCaptionGroup]
```

## Parameters

- `upToTime`: The time up to which the system flushes the queue.

## Return Value

An array of zero or more caption groups.
