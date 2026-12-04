---
title: "captionsNotPresentInPreviousGroups(in:)"
path: /documentation/avfoundation/avassetreaderoutput/provider/captionsnotpresentinpreviousgroups(in:)
url: https://developer.apple.com/documentation/avfoundation/avassetreaderoutput/provider/captionsnotpresentinpreviousgroups(in:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+"
---

# captionsNotPresentInPreviousGroups(in:)

*Instance Method*

Returns the set of captions that are present in the given group but were not present in any group previously vended by calls to next().

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+

```swift
func captionsNotPresentInPreviousGroups(in captionGroup: AVCaptionGroup) -> [AVCaption]
```

## Parameters

- `captionGroup`: The group containing the captions of interest.

## Return Value

An array of AVCaption objects.

## See Also

### Reading media data

- [`next()`](next().md) — Returns the next piece of media data.
